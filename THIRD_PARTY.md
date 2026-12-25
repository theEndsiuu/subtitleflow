# Uchinchi tomon tarkibiy qismlari

- TinyASR modeli uz.tzf (GPL-3.0-or-later): https://huggingface.co/TelegramMessenger/TinyASR
  O‘qitish ma’lumotlari: YODAS v3 (CC BY 3.0)
- TinyASR dvigateli (GPL-3.0): https://github.com/start-life/tinyasr
  commit 27a9038d667b49350b529dfcadb45c210f98be75
- tinyasr-cli (GPL-3.0-or-later): https://github.com/start-life/tinyasr-cli
  commit 05b15c79d4d9e4a8e9802ae4af145cb8b3159087
  O‘zgarish: Cargo.toml mahalliy dvigatelga ulangan (install.sh).
- FFmpeg 9.0.2 (LGPL-2.1-or-later): https://ffmpeg.org/releases/ffmpeg-9.0.2.tar.xz
  configure: --disable-autodetect --disable-network --disable-doc --disable-ffplay --disable-ffprobe --extra-cflags=-mmacosx-version-min=11.0 --extra-ldflags=-mmacosx-version-min=11.0
