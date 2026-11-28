#!/bin/sh
set -e
# Tauri's generated entry may have a space in its filename, and the old one also
# registered the extension's yt-plucker:// scheme. Write the launcher ourselves so the
# ID, categories and icon are correct and no deep-link handler survives.
old="/usr/share/applications/Video Plucker.desktop"
[ -f "$old" ] && rm -f "$old"
cat > /usr/share/applications/video-plucker.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Video Plucker
Comment=Turn video links into files on your device
Exec=yt-plucker %u
Icon=yt-plucker
StartupWMClass=yt-plucker
Terminal=false
Categories=AudioVideo;Video;
EOF
chmod 644 /usr/share/applications/video-plucker.desktop
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor || true
fi
