-- WezTerm ayarları  (belgeler: https://wezterm.org/config/files.html)
local wezterm = require 'wezterm'
local config = wezterm.config_builder()

-- Üstte KDE'nin kendi başlık çubuğu, altında sekmeler; "+" son sekmenin hemen sağında
config.use_fancy_tab_bar = true
config.hide_tab_bar_if_only_one_tab = false
config.show_new_tab_button_in_tab_bar = true

-- Wayland'de WezTerm KDE'nin başlık çubuğu yerine kendi çerçevesini çiziyor.
-- XWayland'de KDE'nin Breeze başlık çubuğu geliyor; ekran ölçeği %100, bulanıklık yok.
config.enable_wayland = false

-- Açılış boyutu (sütun x satır)
config.initial_cols = 135
config.initial_rows = 35

-- Görünüm (KDE Breeze Dark ile uyumlu)
config.color_scheme = 'Breeze'
-- Nerd Font ikonları WezTerm'in içinde gömülü geliyor, ayrıca Nerd Font gerekmez
config.font = wezterm.font 'JetBrains Mono'
config.font_size = 11
config.window_padding = { left = 6, right = 6, top = 4, bottom = 4 }

local bar, bar_hover, fg, fg_dim = '#2a2e32', '#3b4045', '#fcfcfc', '#a1a9b1'
config.window_frame = {
  font = wezterm.font { family = 'Noto Sans', weight = 'Medium' },
  font_size = 10,
  active_titlebar_bg = bar,
  inactive_titlebar_bg = bar,
}
config.colors = {
  tab_bar = {
    active_tab         = { bg_color = '#31363b', fg_color = fg },
    inactive_tab       = { bg_color = bar,       fg_color = fg_dim },
    inactive_tab_hover = { bg_color = bar_hover, fg_color = fg },
    new_tab            = { bg_color = bar,       fg_color = fg_dim },
    new_tab_hover      = { bg_color = bar_hover, fg_color = fg },
  },
}

-- Ctrl+Backspace önceki kelimeyi silsin. WezTerm bunu ^H (Ctrl+H) olarak gönderiyor,
-- kabuk da tek harf siliyor; Alt+Backspace (ESC DEL) fish/bash/zsh'de kelime siler.
-- Ctrl+T yeni sekme (bulunulan sekmeyle aynı yerde), Ctrl+W sekmeyi sormadan kapatır.
-- Bu tuşlar artık terminaldeki programlara gitmez (ör. kabukta Ctrl+W kelime silme).
config.keys = {
  { key = 'Backspace', mods = 'CTRL', action = wezterm.action.SendString '\x1b\x7f' },
  { key = 't', mods = 'CTRL', action = wezterm.action.SpawnTab 'CurrentPaneDomain' },
  { key = 'w', mods = 'CTRL', action = wezterm.action.CloseCurrentTab { confirm = false } },
}

-- Orta tık yapıştırmasın (no-middle-click-paste modülüyle aynı davranış; WezTerm XWayland'de
-- kendi seçimini KDE'nin ayarından bağımsız yapıştırabildiği için burada da kapalı)
config.mouse_bindings = {
  {
    event = { Down = { streak = 1, button = 'Middle' } },
    mods = 'NONE',
    action = wezterm.action.DisableDefaultAssignment,
  },
  {
    event = { Up = { streak = 1, button = 'Middle' } },
    mods = 'NONE',
    action = wezterm.action.DisableDefaultAssignment,
  },
}

-- Kapatırken sorma
config.window_close_confirmation = 'NeverPrompt'

return config
