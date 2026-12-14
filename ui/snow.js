/* Снег для окна Бунта.
   Снежинки «остаются на месте» в пространстве экрана, когда окно двигают, а потом по инерции догоняют его,
   как снег в шаре. Включается в «Настройки → Визуальные настройки». */
(function () {
  'use strict';

  var STORAGE_KEY = 'bunt-snow';
  var DENSITY = 6500;      /* одна снежинка на столько px² окна */
  var MIN_FLAKES = 30;
  var MAX_FLAKES = 180;
  var MAX_JUMP = 500;      /* сдвиг окна за одно событие больше этого считаем «телепортом» (сворачивание, привязка к краю) и игнорируем */
  var MAX_SPEED = 1400;    /* потолок инерционной скорости снежинки, px/с */

  var T = window.__TAURI__;
  var appWindow = null;
  try { appWindow = T && T.window && T.window.getCurrentWindow ? T.window.getCurrentWindow() : null; } catch (_) {}

  var canvas = document.createElement('canvas');
  canvas.id = 'snowCanvas';
  canvas.setAttribute('aria-hidden', 'true');
  /* z-index 15: выше обычного содержимого, но ниже выпадающих списков (20), окон (40) и уведомлений (50) */
  canvas.style.cssText = 'position:fixed;left:0;top:0;width:100%;height:100%;pointer-events:none;z-index:15;display:none';
  document.body.appendChild(canvas);
  var ctx = canvas.getContext('2d');

  var W = 0, H = 0, dpr = 1;
  var flakes = [];
  var sprite = null;
  var enabled = false, running = false, raf = 0, lastT = 0;

  /* положение окна на экране (CSS-пиксели) и накопленный с прошлого кадра сдвиг */
  var pos = null, pendX = 0, pendY = 0;
  var polling = !appWindow || !appWindow.onMoved;   /* вне Tauri (обычный браузер) читаем window.screenX/Y */

  function onWindowPos(x, y) {
    if (pos && running) {
      var dx = x - pos.x, dy = y - pos.y;
      if (Math.abs(dx) <= MAX_JUMP && Math.abs(dy) <= MAX_JUMP) { pendX += dx; pendY += dy; }
    }
    pos = { x: x, y: y };
  }

  function listenTauri() {
    if (polling) return;
    var ratio = function () { return window.devicePixelRatio || 1; };
    try {
      appWindow.outerPosition().then(function (p) {
        if (!pos) onWindowPos(p.x / ratio(), p.y / ratio());
      }).catch(function () {});
      appWindow.onMoved(function (e) {
        var p = e.payload;
        onWindowPos(p.x / ratio(), p.y / ratio());
      }).catch(function () { polling = true; });
    } catch (_) { polling = true; }
  }

  function makeSprite() {
    var light = document.documentElement.getAttribute('data-theme') === 'light';
    var s = document.createElement('canvas');
    s.width = s.height = 32;
    var c = s.getContext('2d');
    var g = c.createRadialGradient(16, 16, 0, 16, 16, 16);
    g.addColorStop(0, 'rgba(255,255,255,1)');
    g.addColorStop(0.45, light ? 'rgba(140,178,206,0.95)' : 'rgba(232,244,255,0.85)');
    g.addColorStop(1, light ? 'rgba(140,178,206,0)' : 'rgba(232,244,255,0)');
    c.fillStyle = g;
    c.beginPath(); c.arc(16, 16, 16, 0, Math.PI * 2); c.fill();
    return s;
  }

  function spawn(anywhere) {
    var z = Math.random();                  /* 0 — далеко, 1 — близко */
    return {
      x: Math.random() * W,
      y: anywhere ? Math.random() * H : -12,
      r: 1.3 + z * 2.6,                     /* размер, px */
      a: 0.35 + z * 0.55,                   /* прозрачность */
      fall: 14 + z * 30,                    /* скорость падения, px/с */
      sway: 5 + Math.random() * 9,          /* качание из стороны в сторону, px/с */
      sf: 0.6 + Math.random() * 0.9,
      ph: Math.random() * Math.PI * 2,
      c: 0.7 - z * 0.55,                    /* насколько снежинку увлекает за собой окно: ближние остаются на месте, дальние едут с окном */
      tau: 0.2 + z * 0.6 + Math.random() * 0.15, /* за сколько секунд «воздух» разгоняет снежинку до скорости окна: лёгкие дальние быстрее, тяжёлые ближние медленнее */
      ux: 0, uy: 0                          /* скорость снежинки относительно экрана, px/с */
    };
  }

  function resize() {
    var w = window.innerWidth, h = window.innerHeight;
    if (w < 1 || h < 1) return;
    var sx = W ? w / W : 1, sy = H ? h / H : 1;
    W = w; H = h; dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    flakes.forEach(function (f) { f.x *= sx; f.y *= sy; });
    var want = Math.max(MIN_FLAKES, Math.min(MAX_FLAKES, Math.round(w * h / DENSITY)));
    while (flakes.length < want) flakes.push(spawn(true));
    if (flakes.length > want) flakes.length = want;
  }

  function frame(now) {
    raf = requestAnimationFrame(frame);
    var dt = Math.min((now - lastT) / 1000, 0.05) || 0.016;
    lastT = now;
    if (polling) onWindowPos(window.screenX, window.screenY);

    var dx = pendX, dy = pendY;                 /* на сколько сдвинулось окно с прошлого кадра */
    pendX = pendY = 0;
    var wx = dx / dt, wy = dy / dt;             /* скорость окна, px/с */
    var t = now / 1000, m = 12, w2 = W + 2 * m, h2 = H + 2 * m;

    ctx.clearRect(0, 0, W, H);
    for (var i = 0; i < flakes.length; i++) {
      var f = flakes[i];
      /* воздух в окне тянет снежинку к скорости окна (с запасом c и задержкой tau): пока окно двигают, она отстаёт,
         а когда окно остановили, ещё немного летит в ту же сторону */
      var k = 1 - Math.exp(-dt / f.tau);
      f.ux += (f.c * wx - f.ux) * k;
      f.uy += (f.c * wy - f.uy) * k;
      f.ux = Math.max(-MAX_SPEED, Math.min(MAX_SPEED, f.ux));
      f.uy = Math.max(-MAX_SPEED, Math.min(MAX_SPEED, f.uy));

      /* положение в окне = скорость на экране минус сдвиг самого окна */
      f.x += f.ux * dt - dx + Math.sin(t * f.sf + f.ph) * f.sway * dt;
      f.y += f.uy * dt - dy + f.fall * dt;

      if (f.x < -m || f.x > W + m) f.x = ((f.x + m) % w2 + w2) % w2 - m;
      if (f.y > H + m) { f.y -= h2; f.x = Math.random() * W; }
      else if (f.y < -m) { f.y += h2; f.x = Math.random() * W; }

      ctx.globalAlpha = f.a;
      var d = f.r * 3;
      ctx.drawImage(sprite, f.x - d / 2, f.y - d / 2, d, d);
    }
    ctx.globalAlpha = 1;
  }

  function start() {
    if (running || !enabled || document.hidden) return;
    sprite = sprite || makeSprite();
    canvas.style.display = 'block';
    resize();
    pendX = pendY = 0;
    if (polling) pos = null;
    running = true;
    lastT = performance.now();
    raf = requestAnimationFrame(frame);
  }

  function pause() {
    running = false;
    cancelAnimationFrame(raf);
  }

  function setEnabled(on, persist) {
    enabled = !!on;
    if (persist !== false) { try { localStorage.setItem(STORAGE_KEY, String(enabled)); } catch (_) {} }
    var toggle = document.getElementById('snowSwitch');
    if (toggle) toggle.setAttribute('aria-checked', String(enabled));
    if (enabled) start();
    else { pause(); canvas.style.display = 'none'; }
  }

  /* Начальное состояние: сохранённое, а если его нет — включено, кроме случая «уменьшить движение» в системе */
  var stored = null;
  try { stored = localStorage.getItem(STORAGE_KEY); } catch (_) {}
  var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  listenTauri();
  window.addEventListener('resize', function () { if (running) resize(); });
  document.addEventListener('visibilitychange', function () { if (document.hidden) pause(); else start(); });
  if (window.MutationObserver) {
    new MutationObserver(function () { sprite = makeSprite(); })
      .observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  }
  var toggle = document.getElementById('snowSwitch');
  if (toggle) toggle.addEventListener('click', function () { setEnabled(!enabled); });

  window.BuntSnow = { setEnabled: setEnabled, isEnabled: function () { return enabled; } };
  setEnabled(stored === null ? !reduce : stored === 'true', false);
})();
