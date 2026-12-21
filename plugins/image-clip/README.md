# AOD_ImageClip

Clips an image with a rotatable rectangle, strip or half-plane using independent horizontal and vertical controls.

![回転した切り抜き枠](../../docs/catalog/assets/previews/image-clip.png)

画像を動かさずに、矩形・帯・直線の片側を残せます。`Horizontal` と `Vertical` は同じ枠の横軸・縦軸です。両方が有効な場合は両条件を満たす部分だけが残ります。初期値は両軸とも100%で元画像を表示します。

## 操作例

- **斜めに片側を残す**：`Enable Width` をオフ、`Height` を0、`Half at Zero (Height)` をオンにして `Angle` を調整します。0°では上側を残し、180°回すと反対側を残します。
- **斜めの帯**：横軸をオフ、`Height Units` を Pixels、`Height` を120にすると幅120pxの帯が残ります。−120なら同じ帯を抜きます。
- **矩形を閉じる**：`Width Units` を Pixels、`Height Units` を Percent、`Height` を50に設定。`Half at Zero (Width)` をオフにして `Width` を400から0に動かすと、高さを保ったまま完全に消えます。
- **左から100px、上から10%切る**：両軸の `Separate` をオンにし、横軸は Pixels で `Left` を100、縦軸は Percent で `Top` を10にします。

## パラメーター

| 項目 | 初期値 | 動作 |
|---|---|---|
| Center / Angle | レイヤー中心 / 0° | 枠の基準点と回転角。正の角度は時計回り。 |
| Enable Width / Enable Height | オン | オフの軸は切り抜きに使わず、設定を隠します。両方オフなら全体を表示します。 |
| Width Units / Height Units | Percent | 軸ごとに Pixels / Percent を選択。100%は元レイヤーの幅／高さです。切り替えると数値はそのままで単位が変わります。 |
| Width / Height | 100 | 中心を通る帯の全幅／全高。正値なら内側、負値なら外側が残ります。 |
| Half at Zero (Width / Height) | オフ | 値がちょうど0のときだけ有効。オフなら全面透明、オンなら0°で横軸は左側、縦軸は上側を残します。 |
| Separate Width / Separate Height | オフ | 軸ごとに `Left / Right` または `Top / Bottom` に切り替えます。非表示の設定値は保持します。 |
| Left / Right / Top / Bottom | 0 | 回転前の枠の各端から内側へ切り込む量。0は切り込みなし。対向する辺が重なるか交差すると全面透明です。 |
| Feather (px) | 0 | 境界を中心に指定幅で透明度を変化させます。 |
| Recenter | オフ | 正の幅・高さまたはSeparateで指定した枠の中心を元レイヤーの中央に合わせて画像ごと移動します。無効な軸・外側・片側の軸では位置を補正しません。 |
| Anti-alias | オン | プレビュー解像度で最低1画素分の境界を滑らかにします。くっきりした二値の境界にするにはオフにしてFeatherを0にします。 |

Separateの基準は元レイヤーと同じ大きさの枠です。`Center` が初期位置で `Angle` が0°ならレイヤーの各端が基準です。コンポジションの寸法やレイヤーのアンカーポイントは変更しません。

## ビルドと検証

ルートで `cargo test -p image_clip`、`just -f plugins/image-clip/Justfile release` を実行します。Windowsの出力は `target/release/AOD_ImageClip.aex` です。インストール後、AE 2025の別プロセスで以下を実行します（PythonにはPillowが必要です）。

```powershell
& 'C:/Program Files/Adobe/Adobe After Effects 2025/Support Files/AfterFX.com' -m -noui -r "$PWD/plugins/image-clip/tests/smoke.jsx"
python plugins/image-clip/tests/verify_smoke.py
```

`target/image-clip-smoke/` に検証用AEP、PNGとレポートを出力します。UIは `mixed-8` で横軸・縦軸の単位表記、`Separate Width` と `Enable Width` の切り替えによる表示・値の復元を確認できます。

## Licensing

This plugin is contributed under MPL-2.0. Its package inherits the workspace
license. The template-derived material also carries the additional permission
in [TEMPLATE-LICENSE.txt](TEMPLATE-LICENSE.txt); that permission does not extend
to the plugin's separately contributed effect implementation.


`utils` and code copied from existing repository plugins remain subject to the
ordinary MPL. When distributing binaries containing such code, make its
corresponding source available and tell recipients how to obtain it, including
any changes to covered files. Third-party dependencies retain their own terms
and notice requirements. Moving excluded code into a generated file does not
give it the template permission.

See the [licensing guide](../../LICENSING.md) and
[contribution terms](../../CONTRIBUTING.md) when working in the original workspace.
