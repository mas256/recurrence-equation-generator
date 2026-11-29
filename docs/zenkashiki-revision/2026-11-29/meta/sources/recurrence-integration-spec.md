# Web問題生成システム（`math-textbooks/recurrence`）連携仕様書（案）

## 1. `recurrence/app.js` 拡張仕様案

### 1.1 追加・拡張する URL パラメータ
* `?problem=<ID>`: 単一問題の復元・表示（最優先・既存）。
* `?batch=<ID1,ID2,...>`: 14問バッチの復元・表示（次点・既存）。
* `?level=<0..6>`: 初期レベル指定（`0`=全レベルもURL初期化時に受理するよう拡張。`?family=` 未指定時は既定 `2`、`?family=` 指定かつ `?level=` 省略時は `0`）。
* `?family=<key>`: `'all'` / 42種 `family` キー / `'authored:<id>'` を受理（複数型まとめ指定用のカンマ区切り許容は任意拡張）。
  * `authored:<id>` は Lv.6 専用のため、`?level=` が省略または `1..5` の場合でも `state.level = 6`（または `0`）に自動補正する。
  * `problems.json` と `authored/level6.json` の双方ロード完了後にバリデーションと初回出題を実行する。
* `?mode=<single|batch>`: `'batch'` 指定時は起動直後に14問バッチ生成を実行（省略時は `'single'`）。

### 1.2 不正値・空集合時のフォールバックと `history.replaceState`
* `level` 不正値は `2`（`family` 指定時は `0`）に、`family` 不正値は `'all'` に、`mode` 不正値は `'single'` にフォールバックする。
* `level` と `family` の組み合わせが 0 件のときは `state.level = 0` へ自動緩和して出題し、UI セレクタも同期する。
* `history.replaceState` は `?problem=<生成ID>` を設定しつつ、元の `level` / `family` の演習コンテキストがリロードや「次の問題」で失われないよう、URL に `&level=<L>&family=<F>` を併記する（または `state` に保持する）。

---

## 2. 全42種 `families` ＋ Lv.6固定問題 と 骨格A各節の対応表

### 2.1 第一部：漸化式の解法
* **序章 0.1.3**: `family=all`（`?level=0&family=all`）、固定シード例 `?problem=<ID>`
* **第1章 1.1（等差・等比・階差・階比）**: `arithmetic`, `geometric`, `arithmetic_difference`, `polynomial_difference`
* **第1章 1.2（定数型と不変量）**: `scaled_constant`, `cases_constant`
* **第2章 2.1（特性方程式型）**: `affine`, `cases_affine`, `cases_affine_fixed`
* **第2章 2.2（非斉次型）**: `polynomial_forcing`, `shifted_scaled`, `difference_scaled`, `cases_exponential_forcing`
* **第2章 2.3（係数 $n$ 依存型）**: `factorial_ratio`, `ratio_power`, `scaled_affine`
* **第3章 3.1（逆数型・対数型）**: `reciprocal_affine`, `reciprocal_forcing`, `reciprocal_scaled`, `cases_logarithmic`, `cases_shifted_logarithmic`
* **第3章 3.2（一次分数型）**: `mobius`
* **第3章 3.3（三角・双曲線置換と対称式）**: **Lv.6 固定問題**（三角/双曲線置換カテゴリ `authored:<id>`）
* **第4章 4.1（隣接3項間・多項型・非隣接）**: `second_order`, `forced_second`, `scaled_second_order`, `multiplicative_second`, `cases_second_distinct`, `cases_second_repeated`, `cases_second_forced`, `cases_second_single_mode`, `cases_second_zero` ＋ **Lv.6 固定問題**（隣接4項間・非隣接型 `authored:<id>`）
* **第4章 4.2（連立漸化式）**: `coupled_symmetric`, `coupled_weighted`, `coupled_forced`, `coupled_scaled`
* **第4章 4.3（和 $S_n$・立式・確率）**: `pure_sum`, `pure_sum_scaled`, `sum_relation`, `weighted_sum`（立式は紙面精選問題が担当）

### 2.2 第二部：解法の選択と演習
* **第5章 5.1.3（Web演習ガイド）**: `level=0&family=all`（10秒型判別トレーニング）
* **第5章 5.3（よくある誤答と落とし穴）**: `cases_*` 全14種（`cases_arithmetic`, `cases_geometric`, `cases_reset` 含む）、`reciprocal_*`, `mobius`, `pure_sum*`
* **第6章 6.1（基礎・標準演習）**: `?level=1&mode=batch` 〜 `?level=4&mode=batch`
* **第6章 6.2（発展・入試難関演習）**: `?level=5&mode=batch`, `?level=6`, **Lv.6 固定問題**（ガウス型・隣接4項間・非隣接型等）
* **第6章 6.3（思考を広げる探究問題）**: **Lv.6 固定問題**（ニュートン法等）

---

## 3. 教科書（LaTeX）側の演習導線テンプレート案（`bookpoint` 活用）
* 通常演習用（節末：型指定＋レベル指定）、ランダム型判別用（`family=all` / `mode=batch`）、特定シード用（`?problem=<ID>`）の3種を用意する。
* ※ 外部URLリンク用のLaTeXマクロ（`\href` 等、既存の `tex/` マクロ定義に合わせる）は執筆前に現行 `発展-new/` のプリアンブル・マクロ定義を確認して確定する。
