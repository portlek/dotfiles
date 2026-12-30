// ==UserScript==
// @name         YouTube Live Toggle
// @namespace    https://github.com/portlek/dotfiles
// @version      1.0.0
// @description  Abonelikler sayfasında canlı yayınları gösterip gizleyen anahtar (arama çubuğunun yanında)
// @downloadURL  none
// @match        https://www.youtube.com/*
// @run-at       document-start
// @noframes
// @grant        none
// ==/UserScript==

(() => {
  'use strict';

  const KEY = 'yt-live-toggle.show';
  const HIDE = 'yt-live-toggle-hide'; // <html>: canlı yayınlar gizli
  const SUBS = 'yt-live-toggle-subs'; // <html>: abonelikler sayfasındayız
  const root = document.documentElement;

  // YouTube rozetin sınıf adını arada bir değiştiriyor; ilki şimdiki, diğerleri eski adlar
  const LIVE_BADGE = [
    '.ytBadgeShapeThumbnailLive',
    '.yt-badge-shape--thumbnail-live',
    '.badge-shape-wiz--thumbnail-live',
    'ytd-thumbnail-overlay-time-status-renderer[overlay-style="LIVE"]',
  ].join(', ');

  const CSS = `
    html.${HIDE}.${SUBS} ytd-browse[page-subtype="subscriptions"] ytd-rich-item-renderer:has(${LIVE_BADGE}) {
      display: none !important;
    }
    /* Satırın ilk videosu gizlenince kalanlar kaymasın: her videonun kenar boşluğu aynı olsun */
    html.${HIDE}.${SUBS} ytd-browse[page-subtype="subscriptions"] ytd-rich-item-renderer[is-in-first-column] {
      margin-left: calc(var(--ytd-rich-grid-item-margin, 16px) / 2) !important;
    }
    #yt-live-toggle {
      display: none;
      flex: none;
      align-items: center;
      gap: 8px;
      height: 40px;
      margin-left: 12px;
      padding: 0 12px;
      border: 0;
      border-radius: 20px;
      background: rgba(0, 0, 0, .05);
      color: #0f0f0f;
      font: 500 14px Roboto, Arial, sans-serif;
      white-space: nowrap;
      cursor: pointer;
    }
    html[dark] #yt-live-toggle { background: rgba(255, 255, 255, .1); color: #f1f1f1; }
    html.${SUBS} #yt-live-toggle { display: flex; }
    #yt-live-toggle:focus-visible { outline: 2px solid currentColor; }
    #yt-live-toggle .track {
      position: relative;
      width: 32px;
      height: 18px;
      border-radius: 9px;
      background: rgba(128, 128, 128, .6);
      transition: background .15s;
    }
    #yt-live-toggle .track::after {
      content: "";
      position: absolute;
      top: 2px;
      left: 2px;
      width: 14px;
      height: 14px;
      border-radius: 50%;
      background: #fff;
      transition: transform .15s;
    }
    #yt-live-toggle[aria-checked="true"] .track { background: #e1002d; }
    #yt-live-toggle[aria-checked="true"] .track::after { transform: translateX(14px); }
  `;

  const showLive = () => localStorage.getItem(KEY) !== '0';

  // YouTube sayfa yenilemeden gezindiği için adres her gezinmede yeniden denetlenir
  function update() {
    const show = showLive();
    root.classList.toggle(SUBS, /^\/feed\/subscriptions\/?$/.test(location.pathname));
    root.classList.toggle(HIDE, !show);
    const button = document.getElementById('yt-live-toggle');
    if (button) {
      button.setAttribute('aria-checked', String(show));
      button.title = show ? 'Canlı yayınları gizle' : 'Canlı yayınları göster';
    }
  }

  // innerHTML kullanılmıyor: YouTube'un Trusted Types kuralı engelliyor
  function addButton() {
    const center = document.querySelector('ytd-masthead #center');
    if (!center || document.getElementById('yt-live-toggle')) return;
    const button = document.createElement('button');
    button.id = 'yt-live-toggle';
    button.type = 'button';
    button.setAttribute('role', 'switch');
    const track = document.createElement('span');
    track.className = 'track';
    button.append('Canlı', track);
    button.addEventListener('click', () => {
      localStorage.setItem(KEY, showLive() ? '0' : '1');
      update();
    });
    center.append(button);
    update();
  }

  const style = document.createElement('style');
  style.textContent = CSS;
  root.append(style);

  update();
  document.addEventListener('yt-navigate-start', update);
  document.addEventListener('yt-navigate-finish', () => { addButton(); update(); });
  window.addEventListener('popstate', update);
  // Başka bir YouTube sekmesinde değiştirilirse burada da değişsin
  window.addEventListener('storage', (e) => { if (e.key === KEY) update(); });

  // Üst çubuk gelene kadar bekle, sonra izlemeyi bırak
  const observer = new MutationObserver(() => {
    addButton();
    if (document.getElementById('yt-live-toggle')) observer.disconnect();
  });
  observer.observe(root, { childList: true, subtree: true });
  addButton();
})();
