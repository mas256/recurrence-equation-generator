# `mas256/recurrence-equation-generator` 改修仕様書

## 1. 総和系（`pure_sum` 等）のネイティブ $S_n$ 生成仕様

### 1.1 対象 `family`
`pure_sum`, `pure_sum_scaled`, `sum_relation`, `weighted_sum`, `difference_scaled`（および新規 `sum_mixed_forcing`）

### 1.2 問題文（`statement`）生成仕様
1. 問題文冒頭に「数列 $\{a_n\}$ の初項から第 $n$ 項までの和を $S_n$ とする．」を出力する。
2. 初期条件 `\sum_{k=1}^{1} a_k = c` $\to$ `S_1 = c`（または `a_1 = c`）、漸化式本体 `\sum_{k=1}^{n+1} a_k` $\to$ `S_{n+1}`、`\sum_{k=1}^{n} a_k` $\to$ `S_n` で生成する。

### 1.3 解答ステップ生成仕様（`S_0 = 0` と `n = 1` 確認）
* **Case A（$S_n$ を先に解く型）**：
  1. $S_1$ と $S_{n+1}, S_n$ の漸化式から $S_n$ の一般項を求める。
  2. 「$n \ge 2$ のとき $a_n = S_n - S_{n-1}$」で $a_n = f(n)$ を導出する。
  3. **$n = 1$ の確認ステップ**：$f(1)$ と $a_1 = S_1$ を比較し、一致すれば統合、不一致なら $a_1$ と $n \ge 2$ に分けて出力する。
* **Case B（$S_n$ と $a_n$ の混在型）**：
  1. $n = 1$ を代入して $S_1 = a_1$ を確定する。
  2. $n \ge 2$ で番号をずらして引き $S_n - S_{n-1} = a_n$ を適用（または $a_{n+1} = S_{n+1} - S_n$ で $S_n$ に統一）する。
  3. 得られた式に $n = 1$ を代入して $a_1$ と一致するか検証する。

### 1.4 Lean 4 証明との整合性
```lean
def S (a : ℕ → ℚ) (n : ℕ) : ℚ := ∑ k ∈ Finset.Icc 1 n, a k
lemma S_zero (a : ℕ → ℚ) : S a 0 = 0
lemma S_one (a : ℕ → ℚ) : S a 1 = a 1
lemma a_eq_S_sub (a : ℕ → ℚ) {n : ℕ} (hn : 1 ≤ n) : a n = S a n - S a (n - 1)
```

---

## 2. 新難易度バリエーション（Lv4〜5向け 7種）の数学的仕様

現行の「$n$ の多項式乗除（`scaled_*`）」中心から脱却するため、以下の新 `family` を追加する。

| `family` 名 | 目標Lv | 漸化式の一般形 | パラメータ制約（0除算・退化回避） | 解法ルート |
| :--- | :---: | :--- | :--- | :--- |
| `scaled_exp_poly` | Lv4〜5 | $a_{n+1} = \dfrac{P(n+1)}{P(n)} r a_n + P(n+1)r^{n+1}(d_1 n + d_0)$ | $r \in \mathbb{Q}\setminus\{0,1\}$, $P(n)=n+c\;(c \ge 0)$, $(d_1,d_0)\neq(0,0)$ | $P(n+1)r^{n+1}$ で割り階差型へ帰着 |
| `factorial_exp_forcing` | Lv5 | $a_{n+1} = (n+k)r a_n + (n+k)!\, r^{n+1} d$ | $k \in \mathbb{Z}_{\ge 1}$, $r, d \in \mathbb{Q}\setminus\{0\}$ | $(n+k)!\,r^{n+1}$ で割り等差型へ帰着 |
| `second_order_mixed_forcing` | Lv5 | $a_{n+2} + p a_{n+1} + q a_n = c r^n + (d_1 n + d_0)$ | $\alpha,\beta \in \mathbb{Q}\setminus\{0\}$, $p=-(\alpha+\beta), q=\alpha\beta$ | 共鳴判定のうえ特殊解を引き斉次3項間へ |
| `two_stage_log_mobius` | Lv5 | $a_{n+1} = B^{\frac{p \log_B a_n + q}{r \log_B a_n + s}}$ | $B \ge 2, a_1 > 0, ps-qr \neq 0$, 有理特性根・分母非零検証 | 対数置換 $\to$ 一次分数型解法の2段階 |
| `two_stage_reciprocal_shift` | Lv5 | $a_{n+1} = \alpha + \dfrac{a_n - \alpha}{p(a_n - \alpha) + q}$ | $q \notin \{0,1\}, p \neq 0, a_1 \neq \alpha$, 全 $n$ で分母非零 | 平行移動 $\to$ 逆数 $\to$ 特性方程式型 |
| `sum_mixed_forcing` | Lv4〜5 | $S_n = p a_n + c r^n + d_1 n + d_0$ | $p, r \notin \{0,1\}$, $a_1 = \frac{cr+d_1+d_0}{1-p}$ で整合 | $a_n = S_n - S_{n-1}$ で非斉次2項間へ |
| `parity_alternating_linear` | Lv4 | $a_{n+1} = p_1 a_n + q_1$（奇）/ $p_2 a_n + q_2$（偶） | $p_1, p_2 \neq 0$（$p_1 p_2 \neq 1$ 標準） | 2ステップ合成で奇数項を解き偶数項を導出 |
