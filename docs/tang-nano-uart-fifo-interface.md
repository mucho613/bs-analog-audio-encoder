# Tang Nano 20K UART受信 / FIFOインターフェース設計

## 目的
PC 側で生成した BS アナログ放送音声部フレームを、USB-Serial(UART) 経由で Tang Nano 20K に連続送信し、FPGA 内で FIFO に蓄えて変調器へ供給するための最小構成インターフェースを定義します。

## 前提条件
- 物理リンクは USB-Serial(UART)
- UART 設定は `3,000,000 baud / 8N1`
- PC 側は `256 byte/frame` をヘッダなしで連続送信する
- 1 フレームは 1ms 周期

## 重要な制約
この方式ではフレーム境界マーカを送らないため、UART 受信で 1 byte 脱落または挿入が起きると、その後のフレーム境界は自動復旧しません。

従って、Phase 1 では以下を前提にします。

- FPGA 側のバイトカウンタは、PC 側の送信開始と同時点で 0 から開始する
- PC 側送信開始前に UART RX と FIFO 書き込み系は初期化済みである
- 再同期が必要な場合は、送信停止して両側を再初期化する

## PC 側送信仕様
- フレームは `[u8; 256]`
- 1 フレーム送信後、次のフレームを間を空けずに続けて送信する
- UART 上の 256 byte を 1 フレームとみなす

## FPGA 側ブロック構成
- UART RX
- RX byte FIFO
- Frame assembler
- Frame FIFO
- DPSK 変調ブロック

## 推奨データフロー
1. UART RX が 8bit の受信完了パルスとともに `rx_data[7:0]` を出力する
2. Frame assembler が受信 byte 数を 0..255 でカウントする
3. 256 byte 蓄積で 1 フレーム完成とみなす
4. 完成フレームを Frame FIFO に投入する
5. 変調器は Frame FIFO から 1ms ごとに 256 byte を消費する

## UART RX 出力インターフェース
UART RX モジュールの出力は最小限、以下を想定します。

```text
rx_data[7:0]   : 受信した 1 byte
rx_valid       : rx_data が有効な 1 クロックパルス
rx_error       : スタート/ストップ/パリティ等の受信エラー
```

## Frame assembler インターフェース
UART RX の直後に置く byte 集約器です。

入力:

```text
clk
rst
rx_data[7:0]
rx_valid
rx_error
frame_fifo_full
```

出力:

```text
frame_fifo_wr_en
frame_fifo_wr_data[7:0]
frame_start
frame_end
frame_index[7:0]
overflow_error
sync_lost
```

## 動作定義
- `rx_valid=1` かつ `frame_fifo_full=0` のとき、`frame_fifo_wr_en=1` として 1 byte 書き込む
- `frame_index` はフレーム内 byte オフセットで、`0..255`
- `frame_index=0` の byte で `frame_start=1`
- `frame_index=255` の byte で `frame_end=1`
- 次の byte で `frame_index` は `0` に戻る
- `rx_error=1` を検出した場合は `sync_lost=1` をラッチし、以降は外部リセットまでフレーム境界の信頼性なしとみなす
- `frame_fifo_full=1` 中に `rx_valid=1` が来た場合は `overflow_error=1` をラッチする

## Frame FIFO インターフェース
Frame FIFO 自体は byte 幅のストリーム FIFO で十分です。

書き込み側:

```text
wr_clk
wr_rst
wr_en
wr_data[7:0]
```

読み出し側:

```text
rd_clk
rd_rst
rd_en
rd_data[7:0]
rd_valid
empty
```

補助信号:

```text
almost_full
overflow
underflow
```

## FIFO 深さの考え方
- 1 フレームは 256 byte
- UART 側は平均 `256,000 byte/s`
- 変調側が 1ms 周期で消費する前提なら、最低でも数フレーム分のバッファが必要

初期値としては `4 frame = 1024 byte` 以上を推奨します。変調開始条件は `2 frame` 以上蓄積後とすると、ジッタ耐性を持たせやすくなります。

## 今後の拡張候補
- フレームヘッダ追加による再同期機構
- CRC 追加によるフレーム破損検出
- FIFO 水位に応じた PC 側フロー制御
