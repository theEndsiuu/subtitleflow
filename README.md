# SubtitleFlow
Mening asosiy maqsadim reelsmaker/youtube video creatorlar vaqtini so'zma so'z qo'lda yozib chiqish vaqtini maksimal qisqartrish.

Videodagi o‘zbekcha nutqdan SRT subtitr yaratadi (lotin alifbosi).
Rust’da yozilgan. Apple Silicon Mac’da sinalgan.

## Yuklab olish

Apple Silicon Mac uchun tayyor ilova: [oxirgi versiya](https://github.com/theEndsiuu/subtitleflow/releases/latest).
DMG ni ochib, SubtitleFlow ni Applications ga sudrang.
macOS ochishga ruxsat bermasa: System Settings > Privacy & Security > Open Anyway.

## Manba kodidan o‘rnatish

Kerak: Rust, Git, FFmpeg (`brew install ffmpeg`).

~~~bash
git clone https://github.com/theEndsiuu/subtitleflow.git subtitleflow && ./subtitleflow/install.sh
~~~

## Ishlatish

~~~bash
./target/release/subtitleflow transcribe video.mp4      # 4 tagacha so‘z
./target/release/subtitleflow transcribe video.mp4 6    # 6 tagacha so‘z
~~~

SRT video yonida yaratiladi. Mavjud SRT ustiga yozilmaydi.

## Uchinchi tomon vositalari

[tinyasr-cli](https://github.com/start-life/tinyasr-cli) va TinyASR dvigateli
GPL-3.0 litsenziyasida. Ularning shartlarini tarqatishdan oldin o‘qing.
