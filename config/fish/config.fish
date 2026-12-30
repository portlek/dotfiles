source /usr/share/cachyos-fish-config/cachyos-config.fish

# overwrite greeting
# potentially disabling fastfetch
#function fish_greeting
#    # smth smth
#end

# mise en sonda etkinleşsin. conf.d'den sonra çalışan parçalar (rocm.fish, yukarıdaki
# CachyOS ayarları) fish_add_path ile fish_user_paths'e dokununca fish ~/.cargo/bin'i
# PATH'in başına geri koyuyor; mise conf.d'de etkinleşirse rustup'ın cargo'su mise'nin
# cargo sarmalayıcısının (mbx) önüne geçiyor ve derlemeler mbx önbelleğini atlıyor.
if type -q mise
    mise activate fish | source
end
