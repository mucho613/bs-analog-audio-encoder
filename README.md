# BSアナログ放送 音声部データエンコーダー

このリポジトリでは、BSアナログ放送の音声部フレームを生成するソフトウェアを実装します。放送仕様と、このプロジェクトで採る実装方針は別文書として管理します。

## 文書構成
- 放送仕様: [docs/bs-analog-audio-spec.md](c:\Users\mucho\workspace\bs-analog-audio-encoder\docs\bs-analog-audio-spec.md)
- 実装内容: [docs/project-implementation.md](c:\Users\mucho\workspace\bs-analog-audio-encoder\docs\project-implementation.md)

## 現在の実装対象
- 初期実装は B モードのフレーム生成
- `FrameGen::next_frame()` が `[u8; 256]` を返す想定
- CLI から複数フレームを `frames.bin` へ書き出す想定
