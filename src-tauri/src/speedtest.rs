use futures_util::StreamExt;
use serde::Serialize;
use std::time::{Duration, Instant};

const DOWNLOAD_URL: &str = "https://speed.cloudflare.com/__down";
const UPLOAD_URL: &str = "https://speed.cloudflare.com/__up";
const LATENCY_SAMPLES: usize = 5;
const DOWNLOAD_BASE_BYTES: usize = 1024 * 1024;
const DOWNLOAD_RAMP_BYTES: usize = 4 * 1024 * 1024;
const UPLOAD_BASE_BYTES: usize = 512 * 1024;
const UPLOAD_RAMP_BYTES: usize = 2 * 1024 * 1024;
const RAMP_THRESHOLD_MBPS: f64 = 8.0;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const LATENCY_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Serialize)]
pub struct SpeedTestResult {
    latency_ms: u32,
    download_mbps: f64,
    upload_mbps: f64,
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len() % 2 == 0 {
        Some((values[middle - 1] + values[middle]) / 2.0)
    } else {
        Some(values[middle])
    }
}

async fn consume_limited(
    response: reqwest::Response,
    limit: usize,
    label: &str,
) -> Result<usize, String> {
    let mut stream = response.bytes_stream();
    let mut received = 0usize;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Не удалось получить данные {label}: {e}"))?;
        received = received
            .checked_add(chunk.len())
            .ok_or_else(|| format!("Слишком большой ответ при {label}."))?;
        if received > limit {
            return Err(format!("Сервер вернул слишком много данных при {label}."));
        }
    }
    Ok(received)
}

async fn measure_latency(client: &reqwest::Client) -> Result<u32, String> {
    let mut samples = Vec::with_capacity(LATENCY_SAMPLES);
    for _ in 0..LATENCY_SAMPLES {
        let started = Instant::now();
        let response = client
            .get(format!("{DOWNLOAD_URL}?bytes=0"))
            .timeout(LATENCY_TIMEOUT)
            .send()
            .await
            .map_err(|e| format!("Не удалось измерить задержку: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Ошибка сервера при измерении задержки: {e}"))?;
        consume_limited(response, 1024, "измерении задержки").await?;
        samples.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    median(samples)
        .map(|ms| ms.round().max(0.0) as u32)
        .ok_or_else(|| "Не удалось измерить задержку.".into())
}

async fn measure_download(client: &reqwest::Client, bytes: usize) -> Result<f64, String> {
    let started = Instant::now();
    let response = client
        .get(format!("{DOWNLOAD_URL}?bytes={bytes}"))
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|e| format!("Не удалось измерить загрузку: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Ошибка сервера при измерении загрузки: {e}"))?;
    let received = consume_limited(response, bytes, "измерении загрузки").await?;
    if received == 0 {
        return Err("Сервер не передал данные для измерения загрузки.".into());
    }
    let seconds = started.elapsed().as_secs_f64().max(f64::EPSILON);
    Ok(received as f64 * 8.0 / seconds / 1_000_000.0)
}

async fn measure_upload(client: &reqwest::Client, bytes: usize) -> Result<f64, String> {
    let started = Instant::now();
    let response = client
        .post(UPLOAD_URL)
        .timeout(REQUEST_TIMEOUT)
        .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
        .body(vec![0u8; bytes])
        .send()
        .await
        .map_err(|e| format!("Не удалось измерить отдачу: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Ошибка сервера при измерении отдачи: {e}"))?;
    consume_limited(response, 64 * 1024, "получении ответа после отправки").await?;
    let seconds = started.elapsed().as_secs_f64().max(f64::EPSILON);
    Ok(bytes as f64 * 8.0 / seconds / 1_000_000.0)
}

#[tauri::command]
pub async fn speed_test() -> Result<SpeedTestResult, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("Bunt/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(LATENCY_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|e| format!("Не удалось подготовить проверку скорости: {e}"))?;

    let latency_ms = measure_latency(&client).await?;
    let first_download = measure_download(&client, DOWNLOAD_BASE_BYTES).await?;
    let next_download_bytes = if first_download >= RAMP_THRESHOLD_MBPS {
        DOWNLOAD_RAMP_BYTES
    } else {
        DOWNLOAD_BASE_BYTES
    };
    let second_download = measure_download(&client, next_download_bytes).await?;

    let first_upload = measure_upload(&client, UPLOAD_BASE_BYTES).await?;
    let next_upload_bytes = if first_upload >= RAMP_THRESHOLD_MBPS {
        UPLOAD_RAMP_BYTES
    } else {
        UPLOAD_BASE_BYTES
    };
    let second_upload = measure_upload(&client, next_upload_bytes).await?;

    Ok(SpeedTestResult {
        latency_ms,
        download_mbps: median(vec![first_download, second_download])
            .ok_or("Не удалось измерить загрузку.")?,
        upload_mbps: median(vec![first_upload, second_upload])
            .ok_or("Не удалось измерить отдачу.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::median;

    #[test]
    fn median_uses_middle_value() {
        assert_eq!(median(vec![9.0, 1.0, 5.0]), Some(5.0));
    }

    #[test]
    fn median_averages_middle_values_for_even_count() {
        assert_eq!(median(vec![8.0, 2.0]), Some(5.0));
    }
}
