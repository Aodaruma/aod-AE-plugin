# P：一般写真・連続階調画像

写真、滑らかなグラデーション、細部を含むイラストなど、連続階調を持つ素材で効果を確認しやすいエフェクトです。

[![P分類の概要グリッド](assets/overview/photo.png)](assets/overview/photo.png)

## AOD_CodecMap

- **分類:** P：一般写真・連続階調画像
- **プレビュー:** 左半分は黒マップで保持、右半分は白マップで強く圧縮。MPEG-4 Part 2、Quantizer=20、Map Isolated。

![AOD_CodecMap](assets/previews/codec-map.png)

H.264・VP9・MPEG-4 Part 2の圧縮と適用範囲をマップで制御します。未来参照は初期OFF。キーフレーム可能なI/Bフレーム除去でデータモッシュも作れます。

### パラメーター

- `Style`: Compression / Blocks / Datamoshから質感を選びます。
- `Compression`: 共通の0〜100で圧縮の強さを調整。0は原画を保持します。
- `Datamosh`: キーフレーム可能なIフレーム除去。
- `Area` / `Map Layer`: 全体またはマップで適用範囲を指定します。
- `Mix`: 原画との合成量。
- `Advanced`: Codec、Motion、Map、Diagnostics。固有の品質値、未来参照、Bフレーム除去、メモリ上限などをまとめています。

v0.3では入力状態によるキャッシュ、連続フレームの圧縮セッション再利用、GOP=1の保持画像経路で再計算を削減します。軽量プレビューにはAEの1/2・1/4解像度を使用します。

## AOD_ColorAjust

- **分類:** P：一般写真・連続階調画像

![AOD_ColorAjust](assets/previews/color-ajust.png)

OKLCH、OKLAB、LAB、HSLなどの色空間で、色相・彩度感・明るさを調整します。

### パラメーター

- `Color Space`: 調整に使用する色空間を選択します。
- `Hue Shift`、`Chroma Scale`、`Lightness Delta`: 色相の回転、彩度成分の倍率、明度差を設定します。
- `Clamp to sRGB`: 出力をsRGB範囲へ制限します。
- `Fallback Preview`: 未対応の組み合わせを確認するためのフォールバック表示です。

## AOD_ColorComposite

- **分類:** P：一般写真・連続階調画像

![AOD_ColorComposite](assets/previews/color-composite.png)

複数の色またはレイヤーを、指定した描画モードと不透明度で順番に合成します。

### パラメーター

- `Number of Composite Inputs`、`Add/Remove Composite`: 合成スロット数を管理します。
- 各`Composite`: 色／レイヤー入力、標準または高度な描画モード、不透明度を設定します。
- `Show Advanced Blend Modes`: 高度な描画モード群の表示を切り替えます。

## AOD_ColorConvert

- **分類:** P：一般写真・連続階調画像

![AOD_ColorConvert](assets/previews/color-convert.png)

RGBとOKLAB、OKLCH、LAB、YIQ、YUV、HSL、HSV、CMYKなどの色空間を相互変換します。

### パラメーター

- `From Color Space`、`To Color Space`: 入力値と出力値の色空間を選択します。
- `Clamp Output 0..1`: 変換結果を0〜1へ制限します。
- `Fallback Preview`: 変換値を画面上で確認しやすくする補助表示です。

### 補足

色空間によっては出力チャンネルが表示用RGBではなくデータ値を表すため、見た目より数値利用を目的とする場合があります。

## AOD_ColorQuantize

- **分類:** P：一般写真・連続階調画像

![AOD_ColorQuantize](assets/previews/color-quantize.png)

k-means／g-means系のクラスタリングで画像の色数を減らします。

### パラメーター

- `Cluster Method`、`Colors (K)`、`Auto Max Clusters`: クラスタリング方式と色数を指定します。
- `Max Iterations`、`Seed`、`Init Method`: 反復回数、乱数、初期化方式を設定します。
- `Color Space`: 色差の計算空間を選択します。
- `Area Similarity Threshold`、`g-means Alpha`、`Selected Colors`: 自動分割や指定色クラスタの条件を調整します。
- `RGB Only`、`Use GPU`: アルファ保持とGPU処理を切り替えます。

## AOD_DisplaceScatter

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_DisplaceScatter](assets/previews/displace-scatter.png)

手続き的なベクトル場と任意マップを使い、画像を連続的に変位・散乱させます。

### パラメーター

- `Scatter Amount`、`Complexity`、`Scatter Algorithm`: 変位量、ノイズ複雑度、散乱方式を設定します。
- `Sampling Distribution`、`Distribution Shape`、`Grain Size`: サンプリング分布と粒度を調整します。
- `Noise Offset`、`Noise W`、`Seed`: ノイズ場の位置、時間軸相当の値、乱数を設定します。
- `Scatter/Grain/Noise Offset Map`: 量・粒度・ノイズ位置をレイヤーまたは入力画像から制御します。
- `Direction`、`Anisotropy`とそのマップ: 散乱方向と異方性を指定します。
- `Texture`: テクスチャ入力、チャンネル、影響度を設定します。
- `Edge Mode`、`Blend Opacity`、`Preserve Alpha`、`Clamp`: 境界処理と最終合成を制御します。

## AOD_FFT

- **分類:** P：一般写真・連続階調画像

![AOD_FFT](assets/previews/fft.png)

画像に2次元高速フーリエ変換を適用し、実部または虚部のスペクトルを出力します。

### パラメーター

- `Output`: 実部／虚部を選択します。
- `Process Width/Height`: FFT処理解像度を指定します。0では入力サイズを使用します。
- `Offset`、`Scale`: 係数を表示・保存するためのオフセットと倍率です。
- `RGB Only`、`Raw Mode`: アルファ保持と32bpcの生係数出力を切り替えます。

### 補足

正確なIFFT再構成には32bpcのRaw Modeが適しています。

## AOD_FourierFilter

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_FourierFilter](assets/previews/fourier-filter.png)

周波数領域のフィルターとマスクを使って、輪郭・低周波・方向成分などを整形します。

### パラメーター

- `Color Space`、`Process Width/Height`、`Target Channels`: 処理空間、解像度、対象チャンネルを指定します。
- `Filter Type`と`Param A–D`: フィルター方式と主要係数を設定します。
- `Param A–D X/Y`: X・Y方向を分離した係数を設定します。
- `Mask Layer/Channel/Strength`、`Invert/Swap Quadrants`: スペクトルマスクの入力と扱いを制御します。
- `Mix`、`Output Gain`、`Use GPU`、`Clamp`: 原画像との混合、出力倍率、GPU、範囲制限を設定します。

## AOD_GradientBlur

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_GradientBlur](assets/previews/gradient-blur.png)

画像または別マップの輝度・RGB・色相彩度の勾配方向に沿って方向性ブラーを適用します。

### パラメーター

- `Vector Mode`、`Gradient Source`: ベクトルの解釈方法と勾配元を選択します。
- `Map Layer`: 別レイヤーを方向マップとして使用します。
- `Blur Radius`、`Samples`、`Strength`: ブラー距離、品質、影響度を設定します。
- `Edge Mode`、`Preserve Alpha`: 境界処理とアルファ保持を制御します。

## AOD_GradientDisplace

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_GradientDisplace](assets/previews/gradient-displace.png)

画像またはマップから得た勾配ベクトルに沿ってピクセルを変位させます。

### パラメーター

- `Vector Mode`、`Gradient Source`、`Map Layer`: 変位ベクトルの方式と入力を選択します。
- `Distance`、`Strength`: 移動距離と効果量を設定します。
- `Edge Mode`、`Preserve Alpha`: 画像外の扱いとアルファ保持を制御します。

## AOD_GlassDisplace

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_GlassDisplace](assets/previews/glass-displace.png)

手続き形状または任意マップから高さと法線を求め、光学的なガラス屈折、割れ・破片形状、連続スペクトルの色分散を画像へ適用します。

### パラメーター

- `Height Source`、`Custom Map Layer`、`Map Channel/Black/White/Invert`: 手続き形状、入力画像、別レイヤーから高さ場を選択します。
- `Shape`、`Center`、`Size / Impact Diameter (px)`、`Aspect`、`Rotation`: 基本形状、全画面の Broken Glass、指定位置から放射状に割れる Impact Glass を選び、位置や向きを調整します。
- `Shard Size (px)`、`Seed`: Broken Glass の破片の大きさと、割れ模様の乱数を設定します。両方の割れ形状で `Show Cracks` をオフにすると破片の位置と傾きを保ったまま縁の屈折だけが消えます。オンでは `Crack Width (px)` で縁の幅を調整できます。
- `Impact Strength (%)`、`Glass Thickness (%)`: Impact Glass の衝撃を強めると放射状のひびが伸び、枝が開いて弧が増えます。厚みを上げると広がりが抑えられ、弧の間隔が広がります。どちらも割れ方を調整する相対値で、`Seed` を固定するとアニメーション中も主亀裂の向きが保たれます。
- `Normal Strength`、`Normal Radius (px)`、`Refraction (px)`: 破片は面と縁の傾き、基本形状と画像マップは指定半径の高さ勾配から法線を求め、Snell の法則に基づく屈折変位を設定します。
- `Chromatic Dispersion`、`Auto Spectral Steps`、`Spectral Steps (Manual)`: N-BK7相当の波長依存屈折率とCIE 1931応答を使う色分散の強さ・積分精度を設定します。分散がゼロなら詳細グループ、自動時は手動段数を非表示にします。
- `Sampling`、`Edge`、`Mix`、`Preserve Input Alpha`: 補間、画像外処理、最終合成を制御します。入力アルファを保持すると、屈折先が完全に透明な場合は元の画素色を使います。色分散では各波長の透明度を色の重みに反映します。
- Final 表示ではアンチエイリアスが常に有効です。画素内の4点で法線を調べ、傾きが変わる境界では4点の屈折結果を合成します。
- `View`、`Clamp (32bpc)`: Final、Height、Normal、Displacement、Shard ID の確認出力と範囲を切り替えます。割れ形状の Height は破片と溝を見分ける相対的な凹凸表示（Relative Relief）です。この画像の勾配から実際の法線は再現できないため、屈折に使う面の向きは Normal で確認します。

## AOD_ImageCalculate

- **分類:** P：一般写真・連続階調画像

![AOD_ImageCalculate](assets/previews/image-calculate.png)

1枚または複数レイヤーに、Blender Math風の算術・比較・三角関数処理を適用します。

### パラメーター

- `Operation`: 加減乗除、指数、比較、丸め、三角関数などの演算を選択します。
- `Input B/C`、`Layer B/C`、`Value B/C`: 第2・第3引数を数値またはレイヤーから指定します。
- `Epsilon`: 除算や比較で使用する微小値です。
- `Channel`、`Calculation Color Space`: 対象チャンネルと演算空間を選択します。
- `Clamp Mode`: None（既定）、Clamp、Wrap、Pingpongから出力範囲の処理を選びます。Noneは32bpcで範囲外の値を保持し、8／16bpcでは0～1に制限します。
- `Use Original Alpha`: 入力アルファを保持し、範囲処理後のRGBへ乗算します。Wrap／Pingpongでアルファも処理するのは、ChannelがRGBAまたはAの場合です。
- `Mix (%)`: 0%で元画像、100%（既定）でエフェクト適用後の画像を出力します。中間値では範囲・アルファ処理後の結果と元画像を混ぜます。

## AOD_ImageCrypt

- **分類:** P：一般写真・連続階調画像

![AOD_ImageCrypt](assets/previews/image-encrypt-decrypt.png)

同じ画像寸法とキーを使い、画素位置・ブロック・チャンネル・ビットプレーンを決定的にスクランブル／復元します。破損耐性を優先する非可逆の視覚フォーマットも備えます。

### パラメーター

- `Operation`: Encode／Decodeを切り替えます。
- `Algorithm`: Coordinate Shear、Block Permutation、Affine Channel Cipher、Combined Legacy、Linear Interleave、Bit-Plane Cipher、Interleave + Bit-Plane、Resilient Replicasを選択します。
- `Key A–D`、`Rounds`: 4語のキーと反復回数を設定します。
- `Block Size`: Block Permutation／Combined Legacyのブロック単位を設定します。
- `Cipher Precision`、`Channels`: チャンネル暗号化の量子化精度とRGB／RGBA対象を指定します。
- `Recovery Redundancy`、`Recovery Interleave`: Resilient Replicasの多重化数と空間分散回数を指定します。

### 補足

機密保護用の暗号ではなく、モーショングラフィックスやグリッチ表現向けの可逆変換です。厳密な復元には同一寸法・ビット深度・キー・設定と、途中で未加工のエンコード画像が必要です。Resilient Replicasは論理解像度を下げる代わりに、局所的な画素破損を中央値で復元するlossy方式です。

## AOD_FakeBlur

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_FakeBlur](assets/previews/fake-blur.png)

Mipmap（既定）、Displacement、縮小画像の再補間によるブラーです。マップの黒を半径0、白を指定半径として空間的に制御します。Displacementはコピーごとにランダムな方向を1つ決め、その方向へ変位させた画像を重ねます。各コピー内では方向を共通にし、変位量をBlur Mapで制御します。

### パラメーター

- `Blur Mode`、`Blur Radius`: 方式と半径。
- `Blur Map`、`Map Channel`、`Invert Map`: マップ入力、輝度／RGBAチャンネル、反転。
- `Evolution`、`Samples`: Displacementの方向の組み合わせの回転（度数）、重ねる枚数。
- `Interpolation`: Nearest／Bilinear／Cubic B-Spline。
- `Edges`、`Mix`、`Processing`: 境界処理、元画像との混合、CPU／GPU。

[操作方法・制限](../../plugins/fake-blur/README.md)

## AOD_ImageClip

- **分類:** P：一般写真・連続階調画像

![AOD_ImageClip](assets/previews/image-clip.png)

水平・垂直を独立に指定し、回転できる矩形・帯・直線の片側で画像を切り抜きます。プレビューは幅82%、高さ54%、角度−24°、ぼかし6pxです。

### パラメーター

- `Center`、`Angle`：画像を固定して枠を移動・回転します。
- `Horizontal`、`Vertical`：軸ごとに有効化し、px／%で指定します。正値は帯の内側、負値は外側を残します。
- `Half at Zero`：0で片側を残します。オフでは0で完全に閉じます。
- `Separate`：左右・上下の端からの切り込み量を個別に指定します。
- `Feather`、`Recenter`、`Anti-alias`：境界のぼかし、切り抜き後の中央配置、境界のアンチエイリアス。

[操作例と単位の基準](../../plugins/image-clip/README.md)

## AOD_ImageResize

- **分類:** P：一般写真・連続階調画像

![AOD_ImageResize](assets/previews/image-resize.png)

画像の上下左右をピクセル数または%で拡張・クリッピングし、回転や指定幅・高さでの出力も行えます。画像の拡大縮小は行いません。

### パラメーター

- `Mode`: Pixels／Percent／Output Sizeから選択します。
- `Top`、`Bottom`、`Left`、`Right`: 展開済みのEdgesグループ内に配置し、Pixels／Percentに合わせて(px)／(%)を表示します。正値でクリップ、負値で拡張。%は元の辺が0%、反対の辺が100%です。
- `All %`: 全4辺の調整量に掛ける係数。0%で無効、100%で指定値どおり、300%で3倍。負値ではクリップ／拡張の方向を反転します。
- `Extend`: None（透明）／Mirror（鏡像反復）／Tile（画像全体の繰り返し）／Repeat（端の画素を引き伸ばす、旧Clamp）を選びます。
- `Angle`: 元のレイヤー中心を軸に時計回りに回転します。初期値0°で、All %から独立しています。
- `Interpolation`: 回転時のみ表示し、Nearest／Bilinearを選びます。
- `Output Width (px)`、`Output Height (px)`: Mode＝Output Sizeでのみ、展開済みのOutput Sizeグループに表示します。画像の倍率を保って指定寸法でクリップ／拡張します。寸法はこちらを優先し、Center Adjustmentグループの%単位の上下左右・All %・Angleから枠の中心を求めます。All %＝0%でも指定サイズは有効です。

プレビューは12°回転した画像を800×430pxの枠にクリップ／拡張し、画像外をMirrorで埋めた例です。詳しい計算例は[プラグインの説明](../../plugins/image-resize/README.md)を参照してください。

## AOD_ImageScaler

- **分類:** P：一般写真・連続階調画像

![AOD_ImageScaler](assets/previews/image-scaler.png)

補間方式・アンカー・画像外処理を指定して、画像を高品質に拡大・縮小します。

### パラメーター

- `Scale Mode`、`Use Reciprocal`、`Scale`: パーセント、指数、2の累乗などの倍率指定を切り替えます。
- `Separate X/Y Scale`: X・Yを個別に拡縮します。
- `Anchor XY`、`Outside Pixels`: 拡縮中心と画像外ピクセルの扱いを指定します。
- `Interpolation`: 最近傍、バイリニア、バイキュービック、Lanczosなどを選択します。
- `Mitchell B/C`、`Lanczos Lobes`、`EQA Radius`: 選択した補間カーネルを調整します。

## AOD_ImageTransform

- **分類:** P：一般写真・連続階調画像

![AOD_ImageTransform](assets/previews/image-transform.png)

AE標準Transformに近いアフィン変換を、多様な再構成フィルターと画像外サンプリングで適用します。

### パラメーター

- `Anchor Point`、`Position`、`Scale`／`Separate Dimensions`: 変換基準、移動、均一またはX／Y個別倍率を指定します。
- `Rotation`、`Skew`、`Skew Axis`、`Opacity`: 回転、傾斜方向、不透明度を設定します。
- `Interpolation`: Nearest、Bilinear、Bicubic、Mitchell-Netravali、Lanczos、Cubic B-Spline、EWA Quadraticを選択します。
- `Mitchell B/C`、`Lanczos Lobes`、`EWA Radius`: 選択中カーネルの形状を動的UIで調整します。
- `Sample Outside Image`、`Outside Pixels`: 画像外を透明にするか、Clamp／Tile／Mirrorで補間するかを切り替えます。

## AOD_MobiusTransform

- **分類:** P：一般写真・連続階調画像

![AOD_MobiusTransform](assets/previews/mobius-transform.png)

複素係数によるメビウス変換で、画像を円弧状・反転状にワープします。

### パラメーター

- `a.re/im`、`b.re/im`、`c.re/im`、`d.re/im`: 変換式 `(az+b)/(cz+d)` の複素係数です。
- `Use Layer Center`、`Center`、`Scale`: 座標系の中心とスケールを設定します。
- `Edge`、`Interpolation`、`Anti-alias`、`Mipmap Bias`: 境界、補間、品質を調整します。

## AOD_ScatterMap

- **分類:** P：一般写真・連続階調画像（補助入力: D）

![AOD_ScatterMap](assets/previews/scatter-map.png)

マップ制御のGather／Swap方式で、ピクセルまたは粒単位の散乱を適用します。

### パラメーター

- `Scatter Mode`、`Amount`、`Radius`、`Grain Size`、`Gather Samples`: 散乱方式と基本量を設定します。
- `Direction`、`Anisotropy`: 散乱分布を方向性のある楕円へ変形します。
- `Grain Kernel`: 形状、サイズ／位置／形状ランダム、密度、カスタムテクスチャを設定します。
- `Fill`、`Fill Opacity`: 粒内部を元テクスチャ、平均、中央値、中心色で塗る方法を選択します。
- `Amount/Radius/Grain Size/Anisotropy Map`: 各値を入力画像または別レイヤーから制御します。
- `Seed`、`Temporal Mode`、`Edge Mode`: 再現性、フレーム変化、境界処理を指定します。
- `Blend Opacity`、`Preserve Original Alpha`、`Clamp`: 原画像との合成と出力を制御します。

## AOD_SeamScale

- **分類:** P：一般写真・連続階調画像

![AOD_SeamScale](assets/previews/seam-scale.png)

プレビューはv0.3.0・AE 2025・16bpcで、入力マップON、横方向グラデーションのR、XのMin50%・Max150%、YのMin/Max100%、アンカー50%、Restore OFF、Seam Channel=RGBAを使用しています。

画像内容に応じたシームを正確な動的計画法で求め、画像を拡大・縮小します。残存画素を保ち、必要に応じて通常のリサイズで元の寸法へ戻せます。

### パラメーター

- `Separate X/Y Scale`: OFFで共通倍率、ONでX/Y個別倍率に切り替えます。
- `Scale (%)`、`Scale X (%)`、`Scale Y (%)`: 拡縮倍率を−400〜400%で指定します。絶対値でシーム処理し、負の軸を反転します。最小1pxです。
- `Restore Original Size`: シーム処理後にバイリニア補間で元のサイズに戻します。
- `Seam Channel`: RGB / RGBA / R / G / B / A / Lightnessから判定成分を選びます。既定RGBAはLightness＋Alphaで、旧版と同じ計算です。画素のRGBAは一緒に移動します。
- `Output`: Image / Seam Map (Displacement)。Seam Mapは同じシームによる横・縦の参照変位をR/G、有効領域をBへ出力します。
- `Use Map Layer`: ONで入力マップとMin/Maxを表示、OFFで通常のScaleを表示します。Separate X/Y Scaleと組み合わせ、不要な倍率は非表示になります。
- `Scale Map Layer` / `Map Channel`: 制御レイヤーと参照成分を選びます。
- `Min / Max Scale`: アンカーからの明るさの絶対距離で倍率を補間します。アンカー50%なら黒と白は同じMaxです。共通・X/Y個別の設定を切り替えられます。
- `Anchor Map Value` / `Anchor Tolerance`: 元の位置を固定する明るさと許容幅です。[入力マップの仕様](../../plugins/seam-scale/LAYER_MAP.md)を参照してください。

処理順はX→Y固定です。復元OFF時は元のキャンバス中央へ配置し、縮小時の余白は透明、拡大時のキャンバス外は切れます。動画は毎フレーム計算するため、解像度・変更量によって時間がかかります。

[実装・検証の詳細](../../plugins/seam-scale/README.md)

### Seam Map出力の例

![Seam Map](assets/previews/seam-scale-map.png)

v0.2.0、AE 2025、512×384の合成素材、共通倍率50%、RGBA、元サイズ復元OFF、32bpc。R/Gの0.5が変位なし、Bの白い領域が縮小後の有効範囲です。表示例はAEのレンダーキューから出力した16bit PNGです。

AE標準のディスプレイスメントマップへ接続する場合は32bpcを推奨します。拡大・元サイズ復元では、座標を補間した結果と直接画像を補間した結果に差が出ます。[接続手順・検証結果](../../plugins/seam-scale/SEAM_MAP.md)を参照してください。この出力はUse Map LayerがOFFのときに使用できます。

## AOD_SeamMap（旧独立版）

新規利用では上のAOD_SeamScaleにある`Use Map Layer`を使用してください。この独立版は既存プロジェクトの互換性のために残しています。

- **分類:** P：一般写真・連続階調画像

![AOD_SeamMap](assets/previews/seam-map.png)

入力マップの明るさから黒・白の倍率を直線補間し、指定した明るさの場所を元の位置に固定します。正確なDPで求めたシームの参照座標に位置補正を加える、独立したエフェクトです。

プレビューはAE 2025で、横方向のグラデーション、Xの黒50%・白150%、Y=100%、アンカー50%、Restore OFFを使用しています。

- `Scale Map Layer` / `Map Channel`: 入力マップとLightness / R / G / B / Aを選びます。
- `Black / White Scale`: 黒・白での倍率。−400〜400%、中間は直線補間します。
- `Separate X/Y Scale`: OFFで共通倍率、ONでX/Y個別の黒・白倍率を使います。
- `Anchor Map Value` / `Anchor Tolerance`: 固定する明るさと許容幅。アンカーの指定で倍率の補間は変わりません。
- `Seam Channel` / `Restore Original Size`: シーム判定チャンネルと、元サイズへの復元を指定します。

複数の固定点の間では位置補正によって実効的な局所倍率が変わります。高解像度では処理負荷が大きい試作版です。[仕様・検証結果](../../plugins/seam-map/README.md)を参照してください。
## AOD_ImagePattern

- **分類:** P：一般写真・連続階調画像

![AOD_ImagePattern](assets/previews/image-pattern.png)

フィードバック、万華鏡、帯状リピート、隙間のない多角形タイルで画像パターンを作り、コピーごとに参照時刻をずらします。

### パラメーター

- `Pattern Mode`: Feedback／Polar Kaleidoscope／Strip Repeat／Polygon Tileを選択します。
- `Center`: 初期値はレイヤーの幅・高さの半分です。座標入力、ポイント選択、キーフレーム、エクスプレッションで直接指定できます。
- Feedbackの`Decay`: 既定値1.0。`Opacity (%)`、`Iterations`、回転・拡縮・移動、合成順序を調整できます。
- Stripの`Angle`、`Width (px)`、`Repeat`: 中心を通る帯を切り取り、法線方向へTile／Mirrorで繰り返します。Angle 0°は水平の帯です。
- Stripの`Clipping`: 両側（Both Edges、初期値）／負側のみ（Negative Edge Only）／正側のみ（Positive Edge Only）／なし（None）。Angle 0°では負側が上、正側が下です。開いた側には画像の続きを描画します。
- Stripの`Overlap Order`: クリッピング解除時の重なり順です。Overは反復番号の大きいスリットが手前、Underは小さいスリットが手前になり、元画像の透明度で合成します。
- Stripの`Strip Rotation`、`Strip Scale X/Y (%)`、`Strip Skew (deg)`、`Strip Skew Axis`: 帯の配置を回転・拡縮・せん断します。
- `Delta Angle`、`Delta Width (px)`、`Delta Mode`: 隣の帯と共有する境界線の角度と、Centerの法線上での境界間隔を変えます。Forward／Reverse／Outward／Ping Pong／Randomを選び、Cycle / RangeとSeedで折り返しや乱数を調整します。
- `Delta X (px)`、`Delta Y (px)`: 境界を維持したまま、帯ごとの内部画像をソース画像のX/Y座標でずらします。初期値0。ずらし量はDelta Modeに従い、Centerの帯が基準です。Time Originを動かしても位置ずれの基準は変わりません。
- Stripの`Split Overlaps`: オン（既定値）は交差した境界でも領域を分割します。オフはCenter側の領域へ戻ってくる境界を省き、重なった部分の追加分割を抑えます。省かれた反復の番号はMirrorとTime Deltaでも維持します。
- `Copies Each Side`: Delta Angle／Width使用時、またはクリッピング解除時の反復数です。1なら中心を含め3枚を描画します。Both Edgesでは境界間に幾何学的な隙間や重なりがなく、外側は透明です。Both EdgesかつAngle／WidthのDeltaが両方0なら、X/YのDeltaを使っていても無制限に反復します。
- Polygonの`Shape`、`Tile Width/Height (px)`: 三角形・四角形・六角形を隙間なく敷き詰めます。
- Polygonの`Repeat`、`Rotation`、`Scale X/Y (%)`、`Skew (deg)`、`Skew Axis`: Tile／Mirrorと格子全体の変形を調整します。
- `Image Affect (%)`／`Strip Image Affect (%)`: 0%はマスクのみ、100%は画像も変形します。途中の影響率にも調節できます。
- `Mix (%)`、`Sampling`、`Edge`: 原画像との混合、補間、画像外の扱いです。EdgeはNone (Transparent)／Extend／Tile／Mirror／Blackを選べます。None（既定）は画像外を透明に、Blackは不透明な黒にします。Blackでも画像内の透明部分は保持し、Time Deltaの参照画像にも適用します。
- Stripの`Edge Direction`: Along Stripは帯の方向に沿ってExtend／Tile／Mirrorを適用し、Image Axesは通常の画像端処理です。
- `Time Delta (frames)`、`Time Origin (i = 0)`、`Time Index Offset`: 基準から1段ごとの参照時刻差です。時間差の基準点はCenterと独立しています。Feedbackでは反復番号とIndex Offsetを使います。
- `Tile Time Direction`: Polygonの時間差を基準タイルからの段数／X方向／Y方向で選びます。`Time Edge`は範囲外の時刻をTransparent／Extend／Loop／Ping Pongで扱います。

### 補足

Polygon Tileの幾何学的な隙間はありません。入力の透明部分や画像外のサンプリングは元の透明度とEdge設定に従います。StripのDelta Angleは共有境界の間に画像を配置し、Image Affect 100%では画像の両端を境界に合わせます。Split Overlapsがオンの場合、境界が交差した箇所は法線方向の順序で領域を割り当てます。プレビューはSplit Overlapsオフ、両側クリップ、EdgeをBlackに設定しています。Blackはクリッピング解除時に他のコピーを覆うことがあります。三角形のCenterは重心です。

Time Delta使用時は境界の並び順と直近の参照画像を再利用します。改善幅と測定条件は[ImagePatternの説明](../../plugins/image-pattern/README.md)の「Time Deltaの処理速度」を参照してください。

PatternTransformからの改名に伴いWave Lattice／Complex Mapを削除しています。旧インスタンスはImagePatternを追加して設定を移してください。詳細は[ImagePatternの説明](../../plugins/image-pattern/README.md)を参照してください。

## AOD_SingularValueDecompose

- **分類:** P：一般写真・連続階調画像

![AOD_SingularValueDecompose](assets/previews/singular-value-decompose.png)

画像を2次元特異値分解し、指定ランクのLow-rank近似として再構成します。

### パラメーター

- `Low Rank (k)`: 再構成に残す特異値の数を設定します。
- `Process Width/Height`: 処理解像度を指定します。0では入力サイズを使用します。
- `RGB Only`: アルファを元画像から保持します。

### 補足

低いkほど大きな構造だけが残り、圧縮・抽象化された見た目になります。

## AOD_PanoramaConvert

- **分類:** P：一般写真・連続階調画像

![AOD_PanoramaConvert](assets/previews/panorama-convert.png)

正距円筒図法・キューブマップ・180°魚眼を相互変換します。プリコンポーズを追加せず、コンポジションのサイズとレイヤーのTransformを維持したまま、エフェクトの出力範囲だけを変更します。プレビューは上段が正距円筒の入力、下段が十字キューブマップの出力です。

### パラメーター

- `Input / Output`: Equirectangular、Cubemap 3x2／6x1／Cross 4x3、Fisheye 180を選択します。
- `Output Width (0 = Input)`: 元解像度での出力幅。0は元レイヤー幅。高さは出力形式から自動計算し、各面が整数ピクセルになるよう幅を丸めます。
- `Pan / Tilt / Roll`: 球面上の向きを変更します。
- `Interpolation`、`Antialiasing`: Nearest／Bilinearと1／4／16サンプルを指定します。

8／16／32bpcに対応します。コンポ外の描画は最終出力で切れます。キューブの面順・向き、入力条件、制約は[使い方](../../plugins/panorama-convert/README.md)を参照してください。

## AOD_PanoramaReframe

- **分類:** P：一般写真・連続階調画像

![AOD_PanoramaReframe](assets/previews/panorama-reframe.png)

正距円筒・Cube Map・Equiangular Cube Map の360度パノラマを、透視・等距離魚眼・平行・アイソメトリック投影で通常の映像に変換します。プレビューには方位グリッドを持つ手続き生成のパノラマを使用しています。

### パラメーター

- `Input Projection`、`Cube Layout`: 適用レイヤーの入力画像の形式を指定します。パノラマ素材へ直接適用し、前段のエフェクトやマスクも反映します。出力サイズは適用レイヤーの寸法に従います。
- `Output Projection`、`Field of View`、`Orthographic Width`: 投影方式と画角を指定します。
- `Rotation Mode`: Euler XYZ／Quaternion WXYZを選択します。UI切り替え時は向きを保持します。
- `Position X/Y/Z`、`Parallax Distance`: 環境画像を連続変形して疑似移動を作ります。距離を超えて移動しても球体の境界で画像が欠けません。
- `Depth Map Layer`、`Depth Near/Far Distance`、`Invert Depth`: 深度レイヤーを指定すると、近い領域ほど視差を強めます。Noneで無効になります。カラーと同じ投影形式・配置の深度画像を使用します。実形状や隠れた領域の復元は行いません。
- `Sphere Scale (%)`: 魚眼・平行・Isometricの球体表示を1〜1000%で拡大縮小します。画角・視差距離とは独立し、紫色のSizeハンドルでも調整できます。
- `Sync AE Camera`、`Sync AE Position`: AEカメラの向き・Zoom、必要に応じて位置を同期します。
- `Edges`、`Interpolation`、`Antialiasing`: 継ぎ目処理、補間、1/4/16サンプルのアンチエイリアスを指定します。
- `Viewport Controls`: Euler／Quaternion共通のリグ。円内部からのドラッグ量に比例して回転し、円の外でも止まりません。円周でロール、水色の右ハンドルで画角、黄色の下ハンドルで視差の基準距離を調整します。回転感度も変更できます。

面配置、座標系、Quaternion補間の制約は[詳細説明](../../plugins/panorama-reframe/README.md)を参照してください。
