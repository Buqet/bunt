(function () {
  'use strict';

  var STORAGE_KEY = 'bunt-holiday-tree';
  var STAGES = [
    'Росток',
    'Молодая ёлочка',
    'Три яруса веток',
    'Почти взрослая ёлка',
    'Пушистая ёлка',
    'Первые игрушки',
    'Разноцветные украшения',
    'Гирлянда и звезда',
    'Сияющая гирлянда',
    'Подарок под ёлкой'
  ];
  var SCALE = [0, 1.35, 0.48, 0.66, 0.84, 1, 1, 1, 1, 1, 1];
  var state = { mode: 'auto', enabled: false, stage: 1 };
  var renderedStage = -1;
  var treeSwitch = document.getElementById('treeSwitch');
  var stageInput = document.getElementById('treeStage');
  var stageLabel = document.getElementById('treeStageLabel');
  var autoButton = document.getElementById('treeAuto');
  var host = document.getElementById('buntXmasTree');
  var sprout = document.getElementById('tree-sprout');
  var trunk = document.getElementById('tree-trunk');
  var crown = document.getElementById('tree-crown');
  var tier3 = document.getElementById('tier-3');
  var tier4 = document.getElementById('tier-4');
  var ornaments1 = document.getElementById('ornaments-1');
  var ornaments2 = document.getElementById('ornaments-2');
  var garland = document.getElementById('garland-group');
  var star = document.getElementById('tree-star');
  var gift = document.getElementById('tree-gift');

  function readState() {
    try {
      var saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || 'null');
      if (saved && (saved.mode === 'auto' || saved.mode === 'manual')) {
        state.mode = saved.mode;
        state.enabled = saved.enabled === true;
        state.stage = Math.max(1, Math.min(10, Math.round(Number(saved.stage) || 1)));
      }
    } catch (_) {}
  }

  function saveState() {
    try { localStorage.setItem(STORAGE_KEY, JSON.stringify(state)); } catch (_) {}
  }

  function stageForDate(date) {
    var month = date.getMonth(), day = date.getDate();
    if (month === 11 && day >= 21) return Math.min(10, day - 20);
    if (month === 0 && day >= 1 && day <= 14) return 10;
    return 0;
  }

  function currentStage() {
    if (state.mode === 'manual') return state.enabled ? state.stage : 0;
    return stageForDate(new Date());
  }

  function setVisible(element, visible) {
    if (element) element.classList.toggle('visible', visible);
  }

  function renderTree(stage) {
    var scale = SCALE[stage];
    var tiers = host.querySelectorAll('.tree-tier');
    var transform = 'scale(' + scale + ')';

    host.setAttribute('aria-label', 'Новогодняя ёлка. Стадия ' + stage + ' из 10: ' + STAGES[stage - 1]);
    host.className = 'holiday-tree bunt-xmas-tree' + (stage >= 9 ? ' holiday-tree-lit' : '');
    sprout.style.transform = stage === 1 ? 'scale(' + scale + ')' : '';
    trunk.style.transformOrigin = '70px 180px';
    trunk.style.transform = transform;
    crown.style.transform = '';
    tiers.forEach(function (tier) {
      tier.style.transform = stage >= 2 ? transform : '';
    });
    setVisible(sprout, stage === 1);
    setVisible(trunk, stage >= 2);
    setVisible(crown, stage >= 2);
    setVisible(tiers[2], stage >= 3);
    setVisible(tiers[3], stage >= 4);
    setVisible(ornaments1, stage >= 6);
    setVisible(ornaments2, stage >= 7);
    setVisible(garland, stage >= 8);
    garland.classList.toggle('garland-lit', stage >= 9);
    star.classList.toggle('star-lit', stage >= 9);
    garland.style.opacity = stage === 8 ? '0.55' : stage >= 9 ? '1' : '';
    setVisible(gift, stage >= 10);
    host.classList.toggle('holiday-tree-lit', stage >= 9);
    host.classList.remove('holiday-tree-changing');
    void host.offsetWidth;
    host.classList.add('holiday-tree-changing');
  }

  function render() {
    var stage = currentStage();
    var visible = stage > 0;
    host.hidden = !visible;
    host.setAttribute('aria-hidden', String(!visible));
    document.body.classList.toggle('holiday-tree-active', visible);
    if (stage !== renderedStage) {
      if (visible) renderTree(stage);
      renderedStage = stage;
    }

    if (treeSwitch) treeSwitch.setAttribute('aria-checked', String(visible));
    if (stageInput) {
      stageInput.value = String(state.mode === 'manual' ? state.stage : Math.max(1, stage));
    }
    if (stageLabel) {
      if (state.mode === 'auto') {
        stageLabel.textContent = stage
          ? 'Авто · Стадия ' + stage + '/10: ' + STAGES[stage - 1]
          : 'Авто: вне сезона';
      } else if (!state.enabled) {
        stageLabel.textContent = 'Выключено вручную';
      } else {
        stageLabel.textContent = 'Стадия ' + state.stage + '/10: ' + STAGES[state.stage - 1];
      }
    }
  }

  if (treeSwitch) {
    treeSwitch.addEventListener('click', function () {
      var stage = currentStage();
      if (state.mode !== 'manual') {
        state.stage = stage || 1;
        state.enabled = stage === 0;
        state.mode = 'manual';
      } else {
        state.enabled = !state.enabled;
      }
      saveState();
      render();
    });
  }

  if (stageInput) {
    stageInput.addEventListener('input', function () {
      state.mode = 'manual';
      state.enabled = true;
      state.stage = Math.max(1, Math.min(10, Number(stageInput.value) || 1));
      saveState();
      render();
    });
  }

  if (autoButton) {
    autoButton.addEventListener('click', function () {
      state.mode = 'auto';
      saveState();
      render();
    });
  }

  readState();
  render();
  window.setInterval(render, 1000);
  window.addEventListener('focus', render);
})();
