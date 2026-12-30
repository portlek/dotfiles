# dotfiles/modules/fish-ctrl-backspace.sh: Ctrl+Backspace önceki kelimeyi silsin.
# Claude Desktop'ın terminal paneli (ve ayarsız WezTerm gibi birçok terminal) Ctrl+Backspace'i
# ^H (Ctrl+H) olarak gönderiyor; fish'te o tek harf siliyordu. Gerçek Ctrl+H de artık kelime siler.
if status is-interactive
    bind ctrl-h backward-kill-word
    bind --mode insert ctrl-h backward-kill-word 2>/dev/null # vi modu açıksa
end
