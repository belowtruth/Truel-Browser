// Native WebView2 event handlers separately reject downloads and permission requests.
(() => {
  'use strict';
  function hide(target, key, value) {
    try {
      Object.defineProperty(target, key, {value, configurable: false, writable: false});
    } catch {}
  }
  for (const key of ['showSaveFilePicker','showDirectoryPicker','showOpenFilePicker',
    'RTCPeerConnection','webkitRTCPeerConnection','WebTransport']) hide(window, key);
  hide(window, 'print', () => {});
  hide(Navigator.prototype, 'share');
  hide(Navigator.prototype, 'canShare', () => false);
  hide(Navigator.prototype, 'globalPrivacyControl', true);
  hide(Navigator.prototype, 'cookieEnabled', false);
  document.addEventListener('dragstart', e => e.preventDefault(), true);
  document.addEventListener('click', e => {
    if (e.composedPath().some(n => n instanceof HTMLInputElement && n.type === 'file')) {
      e.preventDefault();
    }
  }, true);
})();
