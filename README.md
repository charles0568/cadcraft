<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.cadcraft.png" width="128" height="128" alt="CADCraft 圖示">
</p>

<h1 align="center">CADCraft 繁體中文版</h1>

<p align="center">
  <b>開源、免費的 2D／3D 電腦輔助設計（CAD）軟體，介面加上了台灣用語的繁體中文。</b>
</p>

<p align="center">
  <a href="https://github.com/charles0568/cadcraft/releases"><b>⬇ 下載</b></a> ·
  <a href="#安裝">安裝</a> ·
  <a href="#跟官方版有什麼不同">跟官方版的差別</a> ·
  <a href="README.en.md">English README</a>
</p>

> [!NOTE]
> 這是 [storytold/cadcraft](https://github.com/storytold/cadcraft) 的**非官方分支**，只加了繁體中文介面。
> 程式本身由原作者 ArtCraft 團隊開發；這個分支跟原作者沒有關係，也沒有他們的數位簽章。

<p align="center">
  <img src="docs/images/ui-apartment.png" alt="CADCraft 打開一張公寓平面圖：牆、門窗、家具、房間名稱、表格和尺寸標註" width="100%">
</p>

## 這是什麼

CADCraft 是用 Rust 寫的開源 CAD 軟體，操作方式跟大家熟悉的桌面 CAD 很像：

- **指令列**：輸入 `L` 按 Enter 畫線，輸入 `@5<45` 用相對極座標，按右鍵重複上一個指令。
- **物件鎖點、極座標追蹤、正交、格點**，還有掣點編輯。
- **圖層、線型、線寬、顏色**，性質面板可以直接改物件。
- **標註、引線、表格、文字**，支援 TrueType 字型。
- **填充線、圖塊、屬性**，配置（Layout）和視埠，可以列印和輸出 PDF。
- **檔案**：可以開啟和儲存 DXF、DWG（2000～2018 版），也能輸出 SVG、PNG。
- **免費**：MIT 或 Apache-2.0 授權，不用帳號，不用訂閱。

原作者說明它還在**早期開發**階段，功能一直在增加，有些地方可能不穩定。

## 下載

到 **[Releases（發行版本）](https://github.com/charles0568/cadcraft/releases)** 下載最新版：

| 檔案 | 適用 |
|---|---|
| `cadcraft-…-windows-x86_64.zip` | Windows 10／11（64 位元） |
| `cadcraft-…-macos-aarch64.dmg` | Mac（Apple M 系列晶片） |

**版本號怎麼看**：例如 `0.22.1-zh-tw.2`，前面的 `0.22.1` 是原作者的版本，後面的 `zh-tw.2` 是繁體中文版的第 2 版。
繁中版有修改就加 1；原作者出新版（例如 0.23.0）時，從 `0.23.0-zh-tw.1` 重新算。

## 安裝

**Windows**

1. 下載 zip，按右鍵「解壓縮全部」。
2. 打開資料夾裡的 `cadcraft.exe`。
3. 如果跳出「Windows 已保護您的電腦」，按「**其他資訊 → 仍要執行**」。這是因為程式沒有數位簽章，不是病毒。

**Mac**

1. 打開 dmg，把 CADCraft 拖進「應用程式」資料夾。
2. 第一次打開如果被擋，到「**系統設定 → 隱私權與安全性**」，往下找到 CADCraft，按「**強制打開**」。

## 切換成繁體中文

電腦的系統語言是繁體中文（台灣、香港、澳門）時，打開就會自動顯示繁體中文。

要手動切換：選單 **Edit → Interface Language**（中文介面是「編輯 → 介面語言」），選「**繁體中文**」。不用重開程式。

## 跟官方版有什麼不同

只多了繁體中文介面，其他功能跟原作者的版本一樣：

- **翻譯**：從原本的簡體中文翻譯，用 [OpenCC](https://github.com/BYVoid/OpenCC) 轉成台灣用語，再把 CAD 名詞換成台灣常用的說法，例如：

  | 英文 | 繁體中文 | 簡體中文（原本） |
  |---|---|---|
  | Block | 圖塊 | 块 |
  | Viewport | 視埠 | 视口 |
  | Object Snap | 物件鎖點 | 对象捕捉 |
  | Grip | 掣點 | 夹点 |
  | Properties | 性質 | 特性 |
  | Text Style | 文字型式 | 文字样式 |
  | Polyline | 聚合線 | 多段线 |
  | Spline | 雲形線 | 样条曲线 |
  | Hatch | 填充線 | 图案填充 |
  | Command | 指令 | 命令 |

- **字型**：繁體中文介面會用繁體字型。Windows 用新細明體（沒有的話用微軟正黑體），Mac 用黑體-繁。
- **沒有自動更新**：這個版本不會自己更新。原作者出新版後，這裡會再另外發布。

翻譯還沒有經過逐句校對，可能有翻得不順的地方。

## 授權與作者

- CADCraft 原作者：[ArtCraft 團隊](https://getartcraft.com/apps/cadcraft)（[storytold/cadcraft](https://github.com/storytold/cadcraft)）。
- 簡體中文翻譯：@mayloglog；繁體中文是從它轉換、修改而來。
- 授權：[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)，詳見 [NOTICE](NOTICE) 和 [ATTRIBUTION.md](ATTRIBUTION.md)。

完整的英文說明（編譯方法、AI 工具串接、架構等）請看 [README.en.md](README.en.md)。
