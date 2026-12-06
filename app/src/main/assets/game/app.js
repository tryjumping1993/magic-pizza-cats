(() => {
  'use strict';

  const settings = document.getElementById('settings');
  const sound = document.getElementById('sound-enabled');
  const volume = document.getElementById('sound-volume');
  let audio;

  try {
    sound.checked = localStorage.getItem('mpc_sound') !== 'off';
    volume.value = localStorage.getItem('mpc_volume') ?? 50;
  } catch {
    sound.checked = true;
    volume.value = 50;
  }

  function saveSoundSettings() {
    try {
      localStorage.setItem('mpc_sound', sound.checked ? 'on' : 'off');
      localStorage.setItem('mpc_volume', volume.value);
    } catch { /* The settings still apply for this session. */ }
  }

  sound.addEventListener('change', saveSoundSettings);
  volume.addEventListener('change', saveSoundSettings);

  const game = window.initKdsCards({
    getAudioContext() {
      audio ??= new AudioContext();
      if (audio.state === 'suspended') audio.resume().catch(() => {});
      return audio;
    },
    getVolume: () => Number(volume.value) / 100,
    getSoundsEnabled: () => sound.checked,
    openSettings: () => settings.showModal(),
  });

  window.magicPizzaCatsBack = () => {
    if (settings.open) {
      settings.close();
      return true;
    }
    return game.handleBack();
  };
})();
