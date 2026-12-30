#!/usr/bin/env bash
# WezTerm terminali: KDE başlık çubuğu altında sekmeler, "+" son sekmenin yanında, KDE + XDG varsayılan terminali, Ctrl+Alt+T, Dolphin sağ tıkta "Terminali Burada Aç"
source "$DOTFILES/lib/common.sh"
require kwriteconfig6

# xdg-terminal-exec: GLib (gio launch) Terminal=true uygulamaları bununla açar;
# yoksa kendi sabit listesine (konsole, gnome-terminal...) düşer ve KDE ayarını okumaz
pkgs=()
have wezterm || pkgs+=(wezterm)
have xdg-terminal-exec || pkgs+=(xdg-terminal-exec)
if ((${#pkgs[@]})); then
    info "kuruluyor: ${pkgs[*]} (sudo şifresi istenecek)"
    sudo pacman -S --needed --noconfirm "${pkgs[@]}"
fi

link "$DOTFILES/config/wezterm" "$HOME/.config/wezterm"

# Dolphin "Terminalde aç", F4 vb. WezTerm'i kullansın
kset kdeglobals General TerminalApplication wezterm
kset kdeglobals General TerminalService org.wezfurlong.wezterm.desktop
ok "KDE varsayılan terminali: WezTerm"

# Dolphin sağ tık: "Terminali Burada Aç" en üst seviyede (yerleşiği "Eylemler" alt menüsünde kalıyor).
# Yerel servis menüleri çalıştırılabilir olmalı; dosya repoda +x.
link "$DOTFILES/config/kio/servicemenus/wezterm-here.desktop" "$HOME/.local/share/kio/servicemenus/wezterm-here.desktop"
kset dolphinrc ContextMenu ShowOpenTerminal false   # aynı seçenek iki kez çıkmasın

# arch-update, .desktop'ta Terminal=true olan uygulamalar vb. WezTerm'de açılsın
link "$DOTFILES/config/xdg-terminals.list" "$HOME/.config/xdg-terminals.list"

# Ctrl+Alt+T WezTerm'i açsın (Konsole'dan ve başka uygulamalardan alınır)
python3 "$DOTFILES/lib/launch-shortcut.py" org.wezfurlong.wezterm.desktop WezTerm Ctrl+Alt+T
