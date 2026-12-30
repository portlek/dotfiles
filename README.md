# dotfiles

CachyOS / KDE Plasma ayarlarım.

## Kurulum

```sh
git clone https://github.com/portlek/dotfiles.git ~/Projects/dotfiles
cd ~/Projects/dotfiles
./install.sh            # her şey (isteğe bağlı modüller hariç)
./install.sh --all      # istisnasız her şey (isteğe bağlı modüller dahil)
./install.sh --list     # modüller
./install.sh <modül>    # sadece bir modül
./install.sh --wallpaper  # sadece duvar kâğıtları
./install.sh --claude   # sadece Claude Code ve Claude Desktop (isteğe bağlı)
./uninstall.sh --list   # kaldırılabilen modüller
```

Değiştirilen dosyalar `~/.dotfiles-backup/<zaman>/` altına yedeklenir.
Dosyalar symlink olarak bağlanır; repodaki değişiklik doğrudan sisteme yansır.
İstisna: `src/apps` altındaki Rust uygulamaları (autoclicker, snapshots, sound-mixer) derlenip
`~/.local/bin`'e kopyalanır; kaynakları değişince ilgili modülü yeniden çalıştır.

## Yeni modül ekleme

`modules/<ad>.sh` oluştur. 2. satırdaki yorum `--list` çıktısında açıklama olarak görünür:

```bash
#!/usr/bin/env bash
# Kısa açıklama
source "$DOTFILES/lib/common.sh"

link "$DOTFILES/config/foo" "$HOME/.config/foo"
```

Yardımcılar (`lib/common.sh`): `link`, `kset`, `require`, `have`, `kwin_running`, `info/ok/warn/die`.
`build_app <ad>`: `src/apps`'taki Rust uygulamasını derleyip kurar (`cargo` ya da GTK3 yoksa pacman ile gelir). Uygulamalar hiç crate kullanmaz, sistemdeki GTK3'e doğrudan bağlanır. Testler: `cd src/apps && cargo test`.
`lib/launch-shortcut.py <desktop-id> <isim> <tuş>`: bir uygulamaya KDE global açma kısayolu verir.

## Modüller

| Modül | Ne yapar |
|---|---|
| `kwin-win11-snap` | Meta+Up / Meta+Down'ı Windows 11 gibi yapar: sol alt → sol yarı → sol üst → büyüt; geri yönde eski boyut → küçült |
| `alt-tab-primary-screen` | Alt+Tab listesi fare hangi monitörde olursa olsun her zaman ana monitörde (Ekran Ayarları'nda 1. sıradaki) açılır. KWin'in varsayılan görünümünün ("Küçük Görsel Izgarası") bir kopyasını `~/.local/share/kwin/tabbox/thumbnail_grid_primary` olarak üretip onu seçer; KWin güncellemesinden sonra görünüm bozulursa modülü yeniden çalıştır |
| `start-menu-keep-focus` | Başlat menüsünde yazarken, önceden başlatılan bir uygulamanın penceresi açılınca menü kapanmaz ve yazılan silinmez. KWin betiği menü açıkken odak çalma korumasını "Aşırı"ya çıkarır, kapanınca eski seviyesine döndürür. Bu sırada açılan pencere arkada açılır ve görev çubuğunda dikkat ister; menü kapanınca kendiliğinden öne gelmez. Ses, takvim gibi diğer panel pencerelerinde de geçerli; KRunner'da (Alt+F2) değil |
| `no-alt-space` | Alt+Space kısayolunu tamamen kapatır: hangi global eyleme atanmışsa (varsayılan KRunner) ondan çıkarılır, eylemin diğer tuşları kalır (KRunner Alt+F2 ve Ara tuşuyla açılmaya devam eder). Anında geçerli olur. Geri almak: `./uninstall.sh --no-alt-space` |
| `kickoff-no-new-badge` | Uygulama menüsünde yeni kurulan uygulamaların yanındaki "Yeni!" etiketini kapatır |
| `wezterm` | WezTerm terminalini kurar; KDE başlık çubuğunun altında sekmeler, `+` son sekmenin yanında. KDE varsayılan terminali yapar, Ctrl+Alt+T ile açılır. Ctrl+T yeni sekme açar, Ctrl+W sekmeyi sormadan kapatır. Dolphin sağ tık menüsüne "Terminali Burada Aç" ekler |
| `nvidia-power-limit` | NVIDIA GPU güç limitini varsayılanın %80'ine çeker (Afterburner'daki Power Limit gibi); açılışta ve uykudan dönüşte uygulanır. Başka oran: `PERCENT=75 ./install.sh nvidia-power-limit` |
| `numlock` | Bilgisayar açıldığında NumLock her zaman açık gelir; hem KDE oturumunda hem giriş ekranında (Plasma Login Manager) |
| `no-claude-autostart` | Claude Desktop girişte kendiliğinden açılmaz. KDE'nin oturum geri yüklemesi kapanışta açık kalan Claude'u yeniden başlatıyordu; diğer uygulamalar geri yüklenmeye devam eder |
| `power-button` | Kasadaki güç tuşu sormadan, normal şekilde (uygulamalar düzgün kapanarak, zorlamadan) bilgisayarı kapatır. Giriş ekranında da aynı davranır (systemd-logind varsayılanı) |
| `no-sleep-lock` | Bilgisayar boşta kalınca kendiliğinden kilitlenmez ve uyku moduna girmez; elle uyutulursa dönüşte şifre sorulmaz. Elle kilitleme (Meta+L) ve menüdeki Uyku çalışmaya devam eder; ekranın boşta kapanması değişmez. Geri almak: `./uninstall.sh --no-sleep-lock` |
| `no-middle-click-paste` | Fare orta tuşu seçili metni yapıştırmaz (KDE'nin "orta tıkla yapıştır" ayarı kapanır; WezTerm'de de kapalı). Orta tık sekme kapatma, bağlantıyı yeni sekmede açma gibi işlerde çalışmaya devam eder. KWin ayarı sadece açılışta okuduğu için oturumu kapatıp açmak gerekir (modül çalışan KWin hâlâ eski ayardaysa uyarır) |
| `middle-click-autoscroll` | Orta tıkla otomatik kaydırma, Windows'taki gibi: tıkla, fareyi oynat, durdurmak için yine tıkla. Chromium/Electron uygulamalarında (Claude, Discord, VSCodium, Mailspring, Brave…), Spotify, Steam ve Floorp'ta çalışır. Chromium'da bu özellik (`MiddleClickAutoscroll`) Linux'ta kapalı geliyor; AUR'daki [middleclick-autoscroll](https://github.com/LoonixTools/middleclick-autoscroll) uygulamaları bulup bayrakla başlatır, sonradan kurulanları da kendisi ekler. Discord'un menü girişini modül yazar, çünkü paket Discord'un kendi özellik listesini (`MAIN_WINDOW_BLINK_FEATURES`) eziyor. Açık uygulamaları tepsiden de kapatıp yeniden açmak gerekir. Bir uygulamada kapatmak için `middleclick-autoscroll` menüsünde **3**. Qt/KDE (Dolphin, Kate…) ve WebKitGTK uygulamalarında böyle bir özellik yok. Geri almak: `./uninstall.sh --middle-click-autoscroll` |
| `confirm-delete` | Shift+Delete (çöpe atmadan kalıcı silme) önce "emin misin?" diye sorar. Dolphin'de, masaüstünde ve KDE dosya pencerelerinde geçerli; normal Delete (çöpe taşıma) sormadan çalışmaya devam eder |
| `no-session-restore` | Bilgisayar kapatılıp açılınca, kapatırken açık kalan uygulamalar (Floorp vb.) yeniden açılmaz: KDE girişte boş oturumla başlar. Otomatik Başlat'taki uygulamalar yine açılır |
| `video-compress` | Dolphin'de videolara sağ tık > **Video Sıkıştır**: ffmpeg ile (libx264, CRF 28) sıkıştırır, her videonun yanına `<ad>-compressed.<uzantı>` kopyasını yazar (öncekinin üstüne). İlerleme bir terminal penceresinde görünür, bitince bildirim gelir. Terminalden: `video-compress <video>...`. Kalite: `VIDEO_COMPRESS_CRF=23 video-compress ...` (küçük sayı = daha kaliteli, daha büyük dosya) |
| `claude-statusline` | Claude Code'un alt satırında git dalı, model, bağlam doluluğu, oturum ve haftalık kullanım (ccstatusline, AUR'dan). Görünen parçalar `config/ccstatusline/settings.json`'da; `ccstatusline` komutunun ayar ekranından da değişir |
| `claude` | **İsteğe bağlı**, yalnızca `./install.sh --claude` ya da `--all` ile kurulur. Claude Code ve Claude Desktop'ın en güncel sürümlerini CachyOS deposunu beklemeden Anthropic'ten kurar. Claude Code resmi kurucuyla `~/.local`'a gelir ve kendini günceller. Claude Desktop resmi apt deposundaki `.deb`'den (imza ve sha256 doğrulanır) `claude-desktop` pacman paketine çevrilir; güncellemek için komutu yeniden çalıştır. Depo daha yeni bir sürüme geçerse `pacman -Syu` da günceller. Kaldırmak: `./uninstall.sh --claude` (ayarlar ve oturumlar kalır) |
| `claude-skills` | Claude Code'un global skill'leri: `config/claude/skills/<ad>/` klasörleri `~/.claude/skills/<ad>` olarak bağlanır, repodaki değişiklik doğrudan yansır. Şimdilik `conventional-commit` (her commit'te Conventional Commits formatı). Yeni skill eklenince modülü yeniden çalıştır. Kaldırmak: `./uninstall.sh --claude-skills` |
| `snapshots` | **Snapshot'lar** uygulaması (masaüstünde ve uygulama menüsünde): snapper'ın aldığı anlık görüntüleri en yenisi üstte listeler; **Yenile** (F5) ve seçilenleri onayla **Sil** (Delete, çoklu seçim olur). Açılışta kullanılan snapshot silinemez. Şifre sormadan çalışsın diye snapper yapılandırmasında `ALLOW_USERS`'a kullanıcını ekler (snapshot listeleme / oluşturma / silme izni; snapshot içindeki dosyalar yine yalnızca root'a açık) |
| `fish-ctrl-backspace` | fish'te Ctrl+Backspace önceki kelimeyi siler. Claude Desktop'ın terminal paneli Ctrl+Backspace'i Ctrl+H olarak gönderdiği için tek harf siliyordu; artık Ctrl+H kelime siler (`config/fish/ctrl-backspace.fish`) |
| `autoclicker` | Tepside çalışan otomatik tıklayıcı (Wayland'de de çalışır). Varsayılan: Ctrl+1 basılıyken sol, Ctrl+2 basılıyken sağ tık, saniyede en fazla 10. Hız, kısayollar ve mod (basılı tut / aç-kapa) ayar penceresinden değişir. Masaüstüne ve uygulama menüsüne kısayol ekler; tepsi simgesi pencereyi açar, çıkış tepsi menüsünden |
| `mbx` | Rust derleme önbelleği mbx'i kurar ve `mbx doctor` uyarılarını giderir. mise yoksa pacman ile kurar; `mise use --global --tool-option mr_boxington=true rust mr-boxington` ile Rust ve mbx gelir (ikisi de global config'teyse dokunmaz). fish'te mise `config.fish`'in sonunda etkinleşir; yoksa CachyOS/ROCm ayarları `~/.cargo/bin`'i öne alıp `cargo`'nun mbx'i atlamasına yol açıyordu. `mbx setup --global` ile shim ve mise `[wrappers.cargo]` kaydını kurar. `/home` `noatime` ile bağlı olduğundan `~/.cache/mbx`'i fstab'da `relatime` ile kendi üstüne bind mount eder; böylece "en son ne zaman kullanıldı" temizliği çalışır (sudo şifresi ister) |
| `windows-mouse-accel` | Fare ivmesi Windows'taki **İşaretçi hassasiyetini artır** ile birebir aynı: Windows'un varsayılan SmoothMouse eğrisi ve hesabı (her USB paketi ayrı; `m/3.5` → eğri → `×96/150`, piksel kesirleri sonraki pakete taşınır). Her gerçek fareyi `winaccel` servisi (`src/winaccel/winaccel.c`) yakalar ve hareketi "winaccel" sanal faresinden gönderir; KDE'de o sanal fare düz ivmede (1 sayım = 1 piksel) kalır. Fare takılınca servis kendiliğinden başlar. Hız Windows kaydırıcısıyla aynı ölçekte: `SENSITIVITY=12 ./install.sh windows-mouse-accel` (1–20, varsayılan 10 = orta çentik, her çentik 2). Windows'ta ekran ölçeği %100 değildiyse `SCALE=1.25`. Yandaki geri tuşunun çift tıklamasını da engeller: bırakıldıktan sonra 50 ms içinde gelen basış sayılmaz (`DEBOUNCE=80` ile değişir, `0` kapatır; yutulanlar: `journalctl -u 'winaccel@*' -g sekmesi`). Kaldırmak: `./uninstall.sh --windows-mouse-accel`. Not: oyunlar da ivmeli hareketi alır (Windows'ta raw input ivmeyi atlar); oyunda kapatmak için `sudo systemctl stop 'winaccel@*'`, geri açmak için modülü yeniden çalıştır |
| `wallpapers` | Her monitöre ayrı duvar kâğıdı: `wallpapers/monitor_1.png` ana monitöre (Ekran Ayarları'nda 1. sıradaki), `monitor_2.png` varsa ikinciye, `monitor_3.png` üçüncüye… (`.jpg`, `.jpeg`, `.webp` de olur). Takılı olmayan monitörün görseli atlanır, görseli olmayan monitöre dokunulmaz. Kısa yolu: `./install.sh --wallpaper`. Oranı tutmayan görsel ekranı dolduracak şekilde kırpılır |
| `zapfast` | WhatsApp istemcisi **ZapFast**'i AUR'dan (`zapfast-bin`) kurar: Rust ile yazılmış, Electron'suz, hızlı yerel uygulama. Uygulama menüsünden açılır, terminalden `zapfast`. Güncellemeyi paru yapar. Kaldırmak: `./uninstall.sh --zapfast` |
| `mic-easyeffects` | Mikrofondaki cızırtıyı yapay zekâyla temizler (EasyEffects + DeepFilterNet). USB, kablosuz ya da jaklı her mikrofonda çalışır; uygulamalarda ayar gerekmez, hoparlör sesine dokunmaz. Zincir: 80 Hz altını kes → DeepFilterNet → kompresör → limiter (`config/easyeffects/temiz-mikrofon.json`); EasyEffects penceresinden değiştirilip kaydedilince repodaki dosya da güncellenir. Oturum açılınca arka planda başlar. Kaldırmak: `./uninstall.sh --mic-easyeffects` |
| `sound-mixer` | **Ses Mikseri** uygulaması (masaüstünde ve uygulama menüsünde): kulaklık, mikrofon ve ses çalan her uygulama için kaydırıcı ve susturma (ses açan uygulama listeye kendiliğinden girer), ses profili (Duplex / Pro Audio), mikrofonun takılı olduğu yer (arka/ön panel) ve güçlendirmesi. Profil buradan değişince ses seviyesi aynı kalır. Klavye tuşlarıyla yapılan değişiklikler anında yansır. Pencere içeriğine göre kendini boyutlar, elle büyütülüp küçültülemez. `soft-volume` modülüyle birlikte kullanılır. Kaldırmak: `./uninstall.sh --sound-mixer` |
| `soft-volume` | Ses profili (Analog Stereo Duplex ↔ Pro Audio) değişince ses eski seviyede takılı kalmaz. Duplex donanım mikserini kısıyor, Pro Audio ise donanıma dokunmadan üstüne kendi sesini uyguluyordu; iki ses çarpılıyordu. Artık ikisi de yazılımsal ses kullanır (`~/.config/wireplumber/wireplumber.conf.d/50-soft-volume.conf`), donanım 0 dB'de sabit kalır. Her profil kendi seviyesini hatırlar. Mikrofonun donanım kazancı ve girişi (arka/ön panel) kendiliğinden değişmez; ikisi de Ses Mikseri'nden (`sound-mixer`) seçilir. Kazanç komutla da ayarlanır: `MIC_BOOST=2 ./install.sh soft-volume` (0–3, ilk kurulumda 1). Kaldırmak: `./uninstall.sh --soft-volume` |
| `tampermonkey` | Floorp kuruluysa ona Tampermonkey'i ve `config/tampermonkey/*.user.js` script'lerini kurar (Floorp yoksa atlanır). Şimdilik tek script var: YouTube'un Abonelikler sayfasında arama çubuğunun yanına **Canlı** anahtarı koyar; kapatınca o an canlı olan yayınlar listeden gizlenir, tercih hatırlanır. Sadece `https://www.youtube.com/` alan adında çalışır. Kurulumu `/etc/floorp/policies/policies.json` ilkesi yapar (sudo ister); Floorp bunu açılırken okuduğu için açıksa kapatıp açmak gerekir. Script'i değiştirince `@version`'ı artırıp modülü yeniden çalıştır: Floorp'ta açılan Tampermonkey sayfasında Güncelle'ye basmak yeterli. İlke dururken Tampermonkey kapatılabilir ama kaldırılamaz. Kaldırmak: `./uninstall.sh --tampermonkey` (eklenti ve kurulmuş script'ler Floorp'ta kalır, oradan silinir) |
| `spotify` | Spotify'ı (`spotify-launcher`, yoksa pacman ile kurar) günceller ve [SpotX-Bash](https://github.com/SpotX-Official/SpotX-Bash) ile reklamsız yapar (reklam, banner, telemetri engeli; deneysel özellikler açık). Her çalıştırmada SpotX'in en son sürümünü indirir: Spotify güncellendiyse ya da SpotX değiştiyse yeniden yamalar, değişiklik yoksa dokunmaz. Yamalarken açık Spotify kapatılır. Spotify açılırken kendini güncelleyip yamayı silmesin diye menü girişi `--skip-update` ile başlatır (`~/.local/share/applications/spotify-launcher.desktop`); güncellemek için modülü yeniden çalıştır. Premium hesap için `SPOTX_FLAGS=-p ./install.sh spotify` (bayraklar hatırlanır; diğerleri için `bash spotx.sh --help`). Kaldırmak: `./uninstall.sh --spotify` (yamayı geri alır, Spotify kalır) |
