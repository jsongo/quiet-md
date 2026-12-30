# Quiet 设计系统

状态：**2026-11-22 定稿**（用户定的）。先在数据表上落地，正在推到整个应用（进度见 [COMPONENTS.md](COMPONENTS.md)）。和代码对不上时以代码为准：token 在 `src/design/mod.rs`，组件在 `src/design/` 的各个文件，所有组件的查看面板在 `src/gallery/`。

## 一、一句话

**shadcn/ui 的 Nova 色彩 + Vega 空间，弹窗和卡片的边缘用 affectUI 的质感。**

三条原则：

1. **空间感取 Vega。** 控件 36 高，菜单项 32，弹窗内边距 16，表头 40，单元格内边距 8。不要 Maia 那样宽松（胶囊控件、圆角 18 的菜单、表头 48），也不要 affectUI 那样紧凑（28 的控件、13 号字）。
2. **圆润度暂时保持 Vega 的档位。** R = 12 时控件、菜单、弹窗 10，菜单项 8，卡片、对话框 16（见下面「圆角」）。长期想要更圆一些：做法是**给组件提档**（像 Maia 那样，菜单从 md 提到 xl），不是调大基准值 `R`。调 `R` 只是整体按比例缩放，风格的性格不变。
3. **浮起来的东西和卡片，边缘只有一条利落的线。** shadcn 的做法是一圈 1px 边框再套一层阴影，两层叠在一起，边缘发虚。我们改用 affectUI 的做法：0.5px 的细环（用阴影画）加上离边缘较远的淡投影。控件（输入框、选择框、描边按钮）仍用 Vega 的 1px 实线，可点、可输入的边界要清楚。

颜色取 Nova 的中性灰，不用 affectUI 的黑白透明度：affectUI 整体太淡。

### 怎么来的

2026-11-21 起，先是 Nova 色彩加 Maia 空间。之后并排做了一套 affectUI 风格对比（见第六节）。2026-11-22 用户看完两套的对比：

- 整体更喜欢 shadcn，affectUI 太紧凑、太淡；
- 但 affectUI 的弹窗质感更好，原因在边缘；
- Maia 的圆角和留白太大，换成 Vega。

于是定成上面三条。

### 来源

- shadcn/ui：`shadcn-ui/ui` @ `bfa64ff`，MIT。
  - 色彩：`apps/v4/registry/themes.ts`（Neutral）、`apps/v4/registry/styles/style-nova.css`。
  - 尺寸、圆角：`style-vega.css`，并在 ui.shadcn.com/create（Vega / Neutral / Radius Default）上实测核对过。
- affectUI：[flohoeller/affectui](https://github.com/flohoeller/affectui) @ `e627e5b` 的 clean 风格（`components/*-clean.tsx`），MIT。只取了弹窗和卡片的阴影。
- 两者都只搬数值和样式配方，不搬代码，登记在 THIRD_PARTY.md。组件是给 GPUI 写的，用到哪个组件再迁哪个。
- 不参考 BoardUI（Pro 授权，不适合开源仓库）。GPUI Kit（longbridge/gpui-component，Apache-2.0）可作实现参考（在 GPUI 里怎么做菜单的键盘导航、焦点、对话框），不整段搬代码；真有改写过来的，登记在 THIRD_PARTY.md。
- **2026-11-23 起，细节完全照 shadcn 还原**（维护者要求）。逐个组件、逐个属性的对照在 [SHADCN_AUDIT.md](SHADCN_AUDIT.md)；允许保留的偏差只有下面「和 shadcn 的偏差」一节列的三类。

## 二、Token（`src/design/mod.rs`）

有四组：`color`、`chip`、`geo()`、`shadow`，外加一个基准圆角 `R`。

### 颜色 `color`

shadcn Neutral 主题的语义色，浅色、深色各一套，用 `theme::dark()` 选。

| token | 浅色 | 深色 | 用在哪 |
|---|---|---|---|
| `foreground` | #0a0a0a | #fafafa | 正文、表头 |
| `muted_foreground` | #737373 | #a1a1a1 | 说明、图标、行号、占位 |
| `popover` / `card` | #ffffff | #262626 | 菜单、弹窗 |
| `primary` | #171717 | #e5e5e5 | 主按钮、勾选的复选框、开着的开关 |
| `muted` | #f5f5f5 | #262626 | 选中的行、列、格子 |
| `muted` 也用于 | | | 文字按钮的悬停（深色 `muted/50`）和在用（同 shadcn 的 Toggle） |
| `accent` | #f5f5f5 | #404040 | 亮着的菜单项；深色弹层上在用的文字按钮 |
| `accent_hover` | #f5f5f5 | 白 6% | 深色弹层、对话框、卡片上悬停的文字按钮 |
| `secondary_hover` | #e7e7e7 | #2f2f2f | secondary 按钮的悬停：Vega 的 `color-mix(in oklch, secondary, foreground 5%)`，在 OKLCH 的 L 上混（0.92875 / 0.30485） |
| `disabled` | `foreground` 50% | `foreground` 50% | 不可用控件的字：shadcn 没有这个色，是整体 `opacity-50`，所以取 `foreground` 的 50% |
| `border` | #e5e5e5 | 白 10% | 表格线、分隔线 |
| `input` | #e5e5e5 | 白 15% | 输入框、复选框的边 |
| `ring` | #a1a1a1 | #737373 | 焦点环、选区框 |
| `destructive` | #e7000b | #ff6467 | 删除 |

和 shadcn 不同的地方只有允许的那几类，见下面「和 shadcn 的偏差」。

### 和 shadcn 的偏差

只有这三类，其余一律照 shadcn（逐项见 [SHADCN_AUDIT.md](SHADCN_AUDIT.md)）。

**A. 边缘。** 弹层、卡片、对话框用 `shadow::popover()` / `frame()` / `dialog()`：0.5px 细环加投影，代替 shadcn 的 `ring-1 ring-foreground/10` 加 `shadow-*`。原因是维护者 2026-11-22 定的：shadcn 的边框和阴影两层叠在一起，边缘发虚。Toast 的 1px 边加 Sonner 的阴影换成 `toast()`（同样的环，投影浅一档，见「阴影：层级」）。控件（输入框、描边按钮、复选框）仍是 Vega 的 1px 实线。

**B. 圆角。** 基准 R 是 12（Vega 是 10）；档位是我们的加减法，shadcn 现行是乘法（见下面「圆角」，留给维护者定）。macOS 上的圆角画成连续圆角（GPUI 补丁 0047，只改了 Metal 着色器），Windows 和 wgpu 仍是普通圆弧。以后「提档」由维护者决定。

**C. GPUI 限制逼出来的。**

- **深色弹层 #262626、弹层上的 `accent` #404040。** shadcn 的深色页面是 #0a0a0a、弹层 #171717；我们的深色页面是 #1c1c1c，比它的弹层还亮，弹层只能升一档。画在弹层上的 `accent` 跟着升一档（shadcn 官网自己的深色 accent）。
- **深色弹层、对话框、卡片上的文字按钮提一档。** shadcn 用 `muted`（悬停 `muted/50`）。我们的深色弹层本身就是 `muted` 的颜色，画上去看不见，所以在这些面上（`base::raised()`）悬停用白 6%（`accent_hover`）、在用用 `accent`。同样的理由，这些面上日历的「今天」用 `accent`、悬停白 6%，Progress 的轨道用 `accent`。浅色和页面上照 shadcn。
- **浅色输入框铺白底。** shadcn 是透明。GPUI 会把阴影画在元素底下，透明底会透出 shadow-xs 的灰。深色输入框是半透明的 `input/30`，同理去掉 shadow-xs（描边按钮、复选框、开关、outline 的 Toggle 也一样）。
- **块手柄 26 高、42 / 28 宽。** shadcn 的组合（`ButtonGroup` 加两个 outline `icon-xs`）是 24 × 48；我们合成一个按钮，中间不画接缝（维护者 2026-11-24：它是一个控件）。编辑器按固定尺寸摆手柄（和块的首行垂直居中、表格的手柄放在列选择条那一行），尺寸不动，外观照 shadcn。
- **500 字重。** shadcn 的按钮、标签、标题、菜单标签是 font-medium，组件库目前都画 400。原因（GPUI 把 500 匹配成系统字体的常规体）已由 vendor 补丁 0090 修好（2026-12-01），500 现在就是 SF Medium / 苹方中黑；维护者 2026-12-16 看过改前改后的截图，定为组件继续用 400。
- **菜单快捷键的字距**（`tracking-widest`）：GPUI 没有 letter-spacing，把字符拆开、每个后面空 0.1em 来模拟。
- **Spinner 不随文字变色。** shadcn 的 Spinner 是 lucide 图标，颜色是 `currentColor`，跟着所在的文字走。GPUI 的 svg 只用自己样式里的 `text.color` 画（vendor gpui `elements/svg.rs` 的 paint 读 `style.text.color`，不读外层继承的文字样式），组件在 render 时也拿不到外层的文字颜色（继承的文字样式只在排版、绘制时入栈）。所以默认给 `muted-foreground`（我们的 Spinner 多半放在说明文字旁边），其余由调用方 `.color()` 传。
- **Avatar 的描边没有混合模式。** shadcn 是 `after:border-border` 加 `mix-blend-darken`（深色 `lighten`）。GPUI 没有混合模式（`paint_quad` 只按 alpha 叠），所以按底下是什么分开画：占位底（`muted`）和深色下直接画 `border`（结果和 darken / lighten 一样），照片上画黑 10%（亮的边缘压暗一点，暗的照片上几乎看不出，和 darken 的效果相近），有色头像（chip 的 200 底，各通道已不高于 `border`，darken 后几乎不变）不画。
- **对话框遮罩的模糊**（`backdrop-blur-xs`）：GPUI 画不了背景模糊，只有黑 10%。
- **提示气泡不自动换行**（`max-w-xs`）：气泡按行量宽来定位，调用方用 `\n` 分行。
- **焦点环画成空心的一圈**：shadcn 的 `ring-3 ring/50` 是盒子外面 3px 的 box-shadow。GPUI 把阴影整块画在元素底下，透明底的控件（ghost、link）会被涂成一块灰，深色输入框的半透明底（`input/30`）也会透出整块光晕，所以焦点环、输入框的聚焦和出错光晕、`aria-invalid` 的环都是叠在控件上的空心圆角框（`focus::ring` / `focus::halo`），颜色、宽度照旧，从边框外沿往外量（GPUI 按内边距盒摆绝对定位的子元素，有 1px 边的控件让出这 1px）。什么时候显示照 `:focus-visible`，见 [FOCUS.md](FOCUS.md)。
- **悬停、焦点、选中没有 150ms 过渡**（shadcn 的 `transition-all` / `transition-colors` / `transition-[color,box-shadow]`：按钮、输入框、多行输入框、复选框、分段、滑块）。GPUI 的 `hover()`、`group_hover()`、`active()` 是绘制时按指针位置直接套上的样式（vendor gpui `elements/div.rs` 里 `hover_style` 那一段），中间没有插值；`with_animation`（如 `status.rs` 的 Spinner）只从元素出现时起算，不跟状态变化。要渐变，每个控件得自己记住悬停 / 焦点状态（`use_keyed_state` 加 `on_hover`），把声明式的 `hover` 换成按状态算出的颜色，再逐帧重画所在的视图（`Switch` 的滑动、滚动条的悬停就是这样各自做的）。六类控件、每类三四种属性都这样改，代价太大，所以直接切换。开关的滑动照旧是 150ms。

- **弹层的进出动画只有进场，也没有 0.95 的缩放。** shadcn 的菜单、Popover、Dialog、Tooltip 打开时 `fade-in-0 zoom-in-95`，再按弹出方向 `slide-in-from-*-2`（8），菜单、弹窗、对话框 `duration-100`，提示气泡没写时长（tw-animate 默认 150ms）；关上时 `fade-out-0 zoom-out-95` 反着走。我们照做淡入和 8 的位移（`design::motion::Enter`，CSS 的 `ease`；方向取打开时指针在弹层哪一侧：按钮的菜单从上往下、子菜单和右键菜单从左往右；提示气泡按它实际放的那一侧），对话框的遮罩同样 100ms 淡入。两样做不了：
  - **缩放**：GPUI 只有图标和文字的字形精灵带变换矩阵（vendor gpui `scene.rs` 里只有 `MonochromeSprite`、`SubpixelSprite` 有 `transformation`），矩形、阴影、路径都没有，整张卡片缩不了。
  - **退场**：GPUI 每一帧由各个视图的 `render` 重新给出元素，弹层只在调用方还返回它的那几帧存在。设计层既不能在调用方不再返回它以后接着画（元素里有调用方的点击闭包，不能复制，上一帧画好的东西也没有办法留下来重放），要做就得每个调用方把「关着」改成「正在关、100ms 后再拿掉」，菜单、弹层的调用方有六十多处。所以关上是直接消失。Toast 例外：它的显隐由 `toast.rs` 自己管，进出都照 Sonner 做了（见下面尺寸表）。
  - 系统打开「减弱动态效果」时不动；UI 脚本里也不动（点完马上截图不会截到半透明的一帧），设了 `FDL_ANIMATE` 时照常动，方便录帧。
  - Toast 堆叠展开、收起时 Sonner 用 400ms 过渡位置和高度；我们直接跳到位。每条 Toast 的位置由它在堆叠里的序号和前一条量到的高度决定，插值要在 `toast.rs` 里记住每条上一帧的位置，和进出的动画（`motion::Enter` 只管出现时）是两套状态，暂时没做。
- **菜单按调用方给的高度翻面，不按量到的高度。** Base UI 的 Positioner 等弹层量完尺寸再决定往上还是往下（`collisionAvoidance` 的 flip），横向 `align="start"` 放不下时改成 `end`。我们的 `design::hang` 在调用方处理点击的时候就要算出位置，那时菜单还没画，只能用调用方估的高度（`hang(.., Some(高))`）；GPUI 的 `anchored()` 在自己的 prepaint 里只知道调用方给的点和角，拿不到触发器的边界，没法再翻一次。放不下的那一边由 `snap_to_window_with_margin` 推回窗口里（余量 5，Base UI 的 `collisionPadding`）。要彻底照做，得把触发器的边界传进一个会量子元素的定位元素，改所有菜单调用方，留作以后的工作。
- **只有图标的 xs 按钮，图标 16。** shadcn 的 icon-xs 是 `size-3`（12）。侧栏行上的 …、新建、关闭 × 这些地方原来都是 15–16，缩到 12 又小又细（维护者 2026-11-24）。带文字的 xs 仍是 12。

**维护者定为保留（2026-12-16，不在上面三类里）：** 工具栏按钮 28 高（`ButtonSize::Tool`），带文字时左右内边距 8。shadcn 只有 24（icon-xs）和 32（icon-sm）。应用里约 37 处默认用它，改高会动到多处按固定尺寸算的位置。

### 选项颜色 `chip`

单选和多选的选项颜色，shadcn 没有，是我们自己定的：

- 浅色：Tailwind 的 200 作底、800 作字。
- 深色：950 的 60% 作底、400 或 500 作字。
- 九种加灰：蓝、绿、黄、橙、红、粉、紫、青、天蓝（`chip::ALL`），外加灰（`chip::neutral()`：`secondary` 底、`muted-foreground` 字）。
- 旧文件里第 11–20 号颜色仍是飞书的深色一行。

### 圆角 `R` 和档位

和 shadcn 一样，所有圆角都由一个基准值推出来：`design::R = 12`（shadcn Vega 是 10，`--radius: 0.625rem`；2026-11-23 先试 14，定在 12）。

**档位的算法和 shadcn 不同，待维护者定。** shadcn 现行（`globals.css`）是乘法：`--radius-sm: calc(var(--radius) * 0.6)`，md ×0.8，lg ×1，xl ×1.4，2xl ×1.8（3xl ×2.2、4xl ×2.6）。我们是加减法：R − 4 / R − 2 / R / R + 4 / R + 8。R = 10 时两种算法每一档都相同（6 / 8 / 10 / 14 / 18），R = 12 时就分开了。现在保留加减法，没有改。

| 档位 | 我们（加减法） | 值 | shadcn 乘法在 R = 12 时 | 用在哪 |
|---|---|---|---|---|
| sm | R − 4 | 8 | 7.2 | 菜单项 |
| md | R − 2 | 10 | 9.6 | 按钮、输入框、选择框、多行输入框、菜单、弹窗、工具栏按钮、日历的格子 |
| lg | R | 12 | 12 | 分段控件的外框（里面的段 10） |
| xl | R + 4 | 16 | 16.8 | 卡片（页面里的表格外框）、对话框 |
| 2xl | R + 8 | 20 | 21.6 | Toast（Sonner 的 `rounded-2xl`） |
| 固定 | — | 4 | — | 复选框 |
| 胶囊 | `radius::PILL` | — | — | 选项标签、开关 |

- **想更圆：改档位，不改 `R`。** `design::G` 表里，每个圆角都写成 `R - 2.` 这样的形式。要让菜单更圆，就把它的 `R - 2.` 换成 `R + 2.` 或 `R + 4.`。
- **连续圆角（macOS）。** 补丁 0047 把每个圆角画成 Apple 式的连续圆角：半径 r 的角从离角 1.528 r 处开始，是一段超椭圆，在对角线上和半径 r 的圆弧相交；放不下时（胶囊）退回圆弧。Windows（DirectX）和 Linux / 网页（wgpu）的着色器没改，同样的半径画成圆弧。
- **嵌套的圆角照 shadcn 各自的档位，不按「里层 = 外层 − 内边距」算。** shadcn 的菜单是 `rounded-md`（10）、内边距 4、菜单项 `rounded-sm`（8）；分段控件外框 `rounded-lg`（12）、内边距 3、段 `rounded-md`（10）。里外差的是档位，不是内边距，所以要更圆时两层各自提档（菜单 `R - 2.` → `R + 2.`，菜单项跟着 `R - 4.` → `R`）。

### 尺寸 `geo()`

所有尺寸都从 `geo()` 取，不在组件里现写。

| | 值 |
|---|---|
| 字号 | 14（`text-sm`，行高 20）；小字 12（`text-xs`，行高 16） |
| 按钮 | Lg 40、默认 36、Sm 32、Xs 24（12 号字、12 的图标）；左右 10（Xs 8），图标那一侧 8（Sm、Xs 6）；工具栏 28 |
| 输入框、选择框 | 高 36，左右 10；面板里的小号高 32 |
| 多行输入框 | 左右 10、上下 8，最小高 64 |
| 菜单 | 内边距 4；菜单项高 32、左右 8、图标和文字间距 8；分隔线通栏 |
| 表单 | 标签在控件上方 12（`label_gap`，Field 的 gap-3）；页面和对话框里的字段之间 28（`FieldGroup`，gap-7），弹窗里嵌套的 16（`FieldGroup::nested`，gap-4） |
| 弹窗 | 内边距 16，字段之间 16，筛选和排序的行之间 8 |
| 选项标签 | 高 20，左右 8 |
| 复选框、开关 | 16；32×18.4，圆点 16 |
| 分段控件 | 高 36，内边距 3；每段高 29、左右 8（图标在文字前时左 6）、圆角 10；`line` 变体没有底，选中的一段下面 2pt `foreground` 横线 |
| 对话框 | 默认宽 448（AlertDialog 512，`small()` 320），内边距 24，关闭 × 32、距上右 16；窗口窄于 640 时 AlertDialog 的标题居中，`footer_buttons` 把按钮竖排、主按钮在上，`small()` 的两个按钮等宽并排 |
| Toast | 宽 356，内边距 16，间距 6，13 号字，圆角 20（`toast_r` = R + 8，shadcn 的 `.cn-toast` `rounded-2xl`）；结构照 Sonner：类型图标 + 标题（行高 19.5）+ 可选描述（第二行，`muted-foreground`，行高 18.2）+ 可选操作按钮（Xs 的 primary）+ 可选关闭按钮（左上角 20 的圆，伸出 7）；标题和描述照 Sonner 自动换行，不截断。桌面放右下角，离右边和底边各 24（Sonner 默认 `bottom-right`）；手机放顶上、窗口标题栏下面。显示 4 秒，带操作的 6 秒（留出够到按钮的时间）；进出都是 0.4 秒，整条从边上滑进滑出加淡入淡出（Sonner 的 `translateY(100%)`）；按住往边上或左右拖过 45 就关（Sonner 的滑动关闭）；窗口退到后台时所有计时暂停。每个窗口一个堆叠：新的在最前，最多显示 3 条，后面每条上移 14、按中心缩小 5%（露出 14 − 高 × 2.5%，约 12.7）；指针移到堆叠上时展开成一列（间距 14）并暂停所有计时，移开后各自接着走。焦点在提示上时（点过它），Esc 关掉最前面一条，提示都关完后焦点还给原来的地方；焦点在别处时 Esc 照旧给编辑器、菜单、对话框（Radix Toast、Sonner 一样）。同样内容的提示再出现时不叠新的，而是把原来那条移到最前、重新计时 |
| 提示气泡 | 气泡本体离触发器 4（shadcn `sideOffset=4`，箭头伸出约 5，尖碰到触发器），离窗口边至少 5，立即出现（`delay = 0`），150ms 淡入；键盘 Tab 到触发器上也显示；快捷键画成 `Kbd` 键帽放在文字后面 |
| 表格 | 表头 40，单元格左右 8，行高 36（低）或 44（中等），添加记录 36，统计栏 40，分组标题 36 |
| 卡片 | 默认不加内边距（设置分组：里面的 Item 自己带）；`Card::padded()` 是 shadcn 的 `py-6 gap-6`，`small()` 16；`CardHeader` 左右 24、标题 16 / 24 中等字重、说明 14 muted，`CardContent` / `CardFooter` 左右 24 |
| Item | 左右 16、上下 14、文字和控件间距 14（换到下一行时也是 14）；标题 14 / 19.25、只占一行（`line-clamp-1`），说明 14 / 21 muted |
| 日历 | 内边距 12，格子 32、圆角 10；标题行 32，两边 ghost 32 的方形翻页按钮；今天 `muted` 底 `foreground` 字，悬停同 ghost 按钮（深色弹层上提一档，见偏差 C）；整个日历一个 Tab 停靠点，方向键走日期，PageUp / PageDown 换月（⇧ 换年），Home / End 到一周两头，↩ / 空格选 |
| 状态 | Progress 高 6、`muted` 轨道（深色卡片、弹层上 `accent`，偏差 C）、`primary` 段；Avatar 默认 32，占位 `muted` 底 `muted-foreground` 字、常规字重，28 及以上 14 号、更小 12 号，外面一圈 1pt `border`；Notice（Alert）标题和说明行高 20、间距 2，操作按钮在右上（离上 10、右 12） |

### 阴影 `shadow`：层级

阴影按层级分五档（2026-11-27 定）：越高越像离开桌面，投影越深越宽。每档都能一眼分出来，相邻档之间不跳。所有阴影都在 `design::shadow` 里，旧的 `theme::shadow_*` 已删。深色模式下的投影加重（大约 3–4 倍不透明度），环换成白 12–14%。

| 档 | token | 构成（浅色；深色） | 用在哪 |
|---|---|---|---|
| 0 平面 | 无 | — | 侧栏、笔记平面、页面本身 |
| 0 平面 | `plane()` | 只有向左的一点阴影：0 0 1 黑 1.2% + −1 0 6 黑 1.4% | 笔记平面压在侧栏上的左边缘 |
| 1 贴面 | `xs()` | 0 1 2 黑 5%；深色去掉 | 输入框、描边按钮（配 1px `input` 边）——深色下它们半透明，阴影会透出来 |
| 1 贴面 | `sm()` | 0 1 3 黑 10% + 0 1 2 −1 黑 10%；深色去掉 | 分段控件选中的一段 |
| 1 贴面 | `sm_rest()` | 同 `sm()`；深色同（×3） | 不透明的白：滑块 |
| 1 贴面 | `rest()` | 0 1 2 黑 5%；深色同（×3） | 不透明的贴面：正文里的文件卡片、行内按钮静止、关于页的应用图标 |
| 1 贴面 | `frame()` | 0.5px 环（黑 10%）+ 0 1 1 −1 黑 10% + 0 1 2 黑 5%；深色：白 12% 的环 + 0 1 2 黑 40% | 卡片：页面里的表格外框、组件库里的卡片 |
| 1 贴面 | `picked()` | 0.5px 环（黑 10%）+ 0 2 6 −1 黑 8% + 0 1 2 黑 5%；深色：白 14% 的环 + 0 2 6 −1 黑 45% + 0 1 2 黑 30% | 一列静止卡片里被选中的那张（评论栏）：比邻居高一档，投影只出边 5pt（维护者 2026-12-10：要精致、收敛，不用菜单那档） |
| 1 贴面 | `sheet()` | 0 8 22 −2 黑 3.5%（从内缩的框投下） | 卡片墙的卡片、文件夹页的图片；数据表全屏时四周一圈（偏移清零）。自己画 squircle 细线，所以不带环 |
| 1 贴面 | `paper()` | 0 3 10 −2 黑 5%（从卡片自己的框投下） | 文件夹页的文档卡片（2026-12-28 用户定）：近而软，卡片之间的白底不发灰；细线上浅下深，由卡片自己画 |
| 2 短暂浮起 | `toast()` | 0.5px 环（黑 8%）+ 0 4 12 −2 黑 10% + 0 1 3 黑 6%；深色：白 14% 的环 + 0 4 12 −2 黑 42% + 0 1 3 黑 25% | Toast、悬停抬起的行内按钮、拖动中的卡片 / 行（侧栏、文件夹页、正文块、数据表的行和字段配置） |
| 3 浮层 | `popover()` | 0.5px 环（黑 8%）+ 0 8 24 −6 黑 14% + 0 2 6 −2 黑 6%；深色：白 14% 的环 + 0 12 32 −8 黑 60% | 菜单、下拉、弹出面板、浮动工具栏、单元格编辑器、看图时的控制条 |
| 4 对话框 | `dialog()` | 0.5px 环（黑 8%）+ 0 24 48 −12 黑 18% + 0 4 12 −4 黑 6%；深色：白 14% 的环 + 0 24 48 −12 黑 60% | 模态对话框（叠在压暗的窗口上） |
| 特殊 | `sticky()` | 向右的 shadow-sm：1 0 3 黑 10% + 1 0 2 −1 黑 10% | 数据表冻结列的右边缘 |
| 特殊 | `ring(c, w)` | 宽 `w` 的环 | 弹窗里嵌的列表（0.5px `border`）、聚焦光晕 |

- 怎么选：静止在页面上的东西用 1；只在拖动、悬停、几秒提示里出现的用 2；点开才有、点别处就关的用 3；要先处理才能回去的用 4。
- 2 和 3 的环一样（边缘都是 affectUI 那条 0.5px 细线），差在投影：2 的投影大约是 3 的一半深、一半宽，所以 toast 不会比菜单还「高」。
- 文件夹页里文件夹卡片的阴影（`folder_card.rs` 里 `paint_drop_shadows` 画的）是插图的一部分，不在这张表里（2026-12-28 收淡一半）。
- 卡片的环用 10%，和 Vega 卡片的 `ring-foreground/10` 一样浓，只是画成 0.5px。卡片不浮起，所以投影只有 1–2px。
- 边缘为什么不照 shadcn：见上面「和 shadcn 的偏差」A。
- **GPUI 的限制：** 阴影画在元素底下，整块都会被盖住。所以用阴影画边缘的元素，自己必须有不透明的底色（卡片要 `bg(Theme::bg_body())`）。半透明的东西（比如颜色块）只能用 1px 边框。

### 字重

shadcn 的表头、标签、按钮是 500；组件库的按钮、标签、徽章、分段用常规字重 400（维护者 2026-12-16 看过截图后定）。以前 GPUI 把 500 匹配成系统字体的常规体；vendor 补丁 0090（2026-12-01）以后，500 就是 SF Medium、苹方中黑，和浏览器一样，不用另打包字体。已经写了 `FontWeight::MEDIUM` 的地方（表头、历史版本、文件夹页卡片等）和飞书主题的标题都随之变成中等字重。

## 三、组件

组件库在 `src/design/`，清单、用法约定和替换进度见 [COMPONENTS.md](COMPONENTS.md)。下表是数据表 `src/table/style.rs` 里的名字（现在都转发到组件库）和它们的要点。

| 组件 | 对应 shadcn | 要点 |
|---|---|---|
| `primary_btn` | Button default | `primary` 底，悬停 `primary/80`，36 高、圆角 10 |
| `plain_btn` | Button outline | `border` 细边加 `xs`；深色 `input` 边、`input/30` 底 |
| `ghost_btn` / `icon_btn` / `tool_btn` | Button ghost | 无底，悬停和在用 `muted`（深色悬停 `muted/50`；深色弹层上提一档）；工具栏 28 高 |
| `danger_btn` | Button destructive | `destructive` 的浅底和字 |
| `field_box` / `input_box` | Input | `input` 细边，36 / 32 高，圆角 10；输入中是 `ring` 边加 3pt 的 `ring/50` 光晕 |
| `area_box` | Textarea | 圆角 10，左右 10、上下 8 |
| `select_trigger` / `select_box` / `pick_box` | SelectTrigger | 输入框的外观，展开时和输入中一样 |
| `field_label` | Label | 14，`foreground`，在控件上方 12 |
| `checkbox` | Checkbox | 16，圆角 4，勾上是 `primary` |
| `switch` | Switch | 32×18，开 `primary`、关 `input` |
| `segmented` / `seg_track` / `segment` | Tabs | `muted` 底，36 高、圆角 12、内边距 3；选中的一段白底加 shadow-sm（深色 `input/30` 加 `input` 边）、圆角 10 |
| `swatch` | — | 颜色块；选中时 2pt 的环，用边框画（半透明） |
| `design::Slider` | Slider | 轨道 6pt `muted`、已选段 `primary`；滑块 16pt 白底（深色也是白，`bg-white`）、`primary` 边、shadow-sm（深色保留），悬停和键盘焦点 4pt `ring/50` 光晕；`vertical()` 竖向 |
| `tag` / `link_chip` / `person` | Badge | 高 20，胶囊，12 号字 |
| `popover` | DropdownMenuContent / PopoverContent | `popover` 底，圆角 10，`shadow::popover()`，无描边 |
| `menu_row` / `menu_item` / `list_row` / `menu_title` / `menu_rule` | DropdownMenuItem / Label / Separator | 32 高、圆角 8；亮的行 `accent` 底、`accent-foreground` 字；不可用整行 50%；分隔线 `border`，0.5pt，左右各收进 12（和行里的图标、文字对齐；维护者 2026-11-24 定的） |
| 编辑器的浮动工具条、块手柄 | Toggle、ButtonGroup、Popover 拼成（`design::toolbar`） | 工具条 popover 底、内边距 4、工具 32 高、间距 4；按下 / 展开 `muted`，不加阴影；块手柄是一个 outline xs 按钮，类型图标和 ⋮⋮ 之间不画线 |
| `inset_list` | — | 弹窗里嵌的列表：菜单的外观、0.5px 环，不浮起 |
| `panel_title` / `close_btn` / `kbd` / `chip_x` | — | 面板标题、关闭按钮、快捷键、选项上的 × |

数据表网格本身（shadcn 只有静态表格）：

- 表头不铺底色，字用 `foreground`。
- 选中的格子和行用 `muted`。
- 选区外面一圈 2pt 的 `ring` 框；选区里的当前格子不铺底，描 1pt 细框（和 Excel 一样）。
- 嵌在页面里时，整张表是一张卡片：圆角 16，`shadow::frame()`，没有边框。

## 四、怎么用、怎么扩

- 界面只用 `src/design/` 的组件和 token（数据表里也可以用 `style.rs` 的转发名）。不写十六进制颜色，不现场写圆角、边框和阴影。
- **指针**（用户 2026-12-05 定，改掉 #538 的「全用箭头」）：
  - 手型（`design::Pointer::cursor_control()`，常量 `design::CONTROL_CURSOR`）给**控件**：按钮和图标按钮、下拉框（Select 的触发框）、开关和复选框和单选和评分星的点击区、标签页 / 分段、色块、滑块、可点的标签和卡片、日历的日期、「添加」条、面包屑和链接。`Button`、`Toggle`、`Field::select`、`Segment`、`Swatch`、`Slider` 自带；自己画的可点区域用 `cursor_control()`，不要写 `cursor_pointer()`。
  - 箭头给**行**：菜单和下拉列表里的项（Radix 的 item 是 `cursor-default`）、侧栏 / 文件夹页 / 搜索结果 / 版本历史这类选中用的列表行、数据表的格子和表头、窗口标题栏和 Windows / Linux 的窗口按钮；**不可用**的控件一律箭头。
  - 文字 I 形；拖动的手柄 `OpenHand`（拖动中 `ClosedHand`）；改大小的边 `ResizeLeftRight` / `ResizeUpDown`；画板沿用 Excalidraw 的指针。
  - 检查：`tools/harness/pointer_cursors.py` 把指针移到组件库和应用里的各个控件上，读出这一帧要的指针（GPUI 补丁 0049 `Window::cursor_style_now`）。新加控件时在里面补一项。
- **缺一个组件：**
  1. 先在 shadcn 源码里找对应组件，颜色看 `style-nova.css`，尺寸和圆角看 `style-vega.css`。
  2. 浮层和卡片的边缘用 `shadow::popover()` / `shadow::frame()`，不照抄 shadcn 的 `ring-1` 加 `shadow-md`。
  3. 写成 `src/design/` 里的一个组件（`RenderOnce` 结构体），加进组件库面板（`src/gallery/pages.rs`，至少一个能操作的实例），登记到 COMPONENTS.md。
- **缺一个 token：** 从 shadcn 的主题和比例尺里取，加进 `src/design/mod.rs`。新圆角写成 `R ± n` 的形式。
- **组件库面板：** `scripts/components.sh` 编译并单独打开（就是 `quiet_md --components`，UI 脚本里用 `QUIET_MD_COMPONENTS=1`），不开主窗口、不碰文档库。左边是组件目录，右边是当前组件：先是能操作的实例（能点、能切换、能打字、菜单能开能选、弹窗能开关），再是悬停态、展开态、不可用等静态对照。顶部切换浅色、深色、浅深对照。改了 token 或组件，先在这里看一遍浅色和深色。

## 五、接下来

1. ~~把 `style.rs` 里的函数整理成正式组件，移到 `src/design/`~~（2026-11-22 完成）。
2. 应用里其他部分按模块迁移：应用外壳的菜单已换完，剩下的顺序见 COMPONENTS.md。
3. ~~字体：评估打包一款有中等字重的界面字体，补上 shadcn 的 500 字重~~（不用打包：补丁 0090 以后系统字体的 500 就是 Medium；组件继续用 400，维护者 2026-12-16 定）。
4. 圆角提档：等整体迁移完，再按第二节的做法试更圆的一版。

## 六、对比用的 affectUI 风格（代码已删除）

定稿前代码里并排做过一整套 affectUI 风格（`design::Look::Affect`、`QUIET_MD_LOOK=affect`），用来逐个组件对比。2026-11-22 建组件库时删掉了：token 和组件不再按风格分支，组件陈列（现在的组件库面板）改成浅色、深色对照。两套当时的对比留在下表。

| | 定稿（shadcn） | affectUI（Clean） |
|---|---|---|
| 正文 | 14 | 13 |
| 按钮 | 高 36，圆角 8 | 高 28，圆角 6 |
| 输入框 | 36 / 32，圆角 8 | 32（表单）/ 28（面板），圆角 8 / 6 |
| 控件边缘 | 1px 实线 `input` 加 shadow-xs | 0.5px 环（黑 8%）加很淡的投影 |
| 弹窗、卡片边缘 | 同右（从 affectUI 取来的） | 0.5px 环加投影 |
| 颜色 | 中性灰阶的实色 | 黑白加透明度：字 88% / 61% / 45% / 30%，底 3–6% |
| 菜单 | 圆角 8，行高 32、圆角 6 | 圆角 12，行高 32、圆角 8，分隔线两端缩进 6 |
| 弹窗 | 内边距 16，间距 16 | 内边距 14，间距 12 |
| 选项标签 | Tailwind 200 底 / 800 字，胶囊 | 色相 12% 底 / 深一档的字，圆角 5 |
| 焦点、选区 | 灰色 `ring` | 蓝色（`rgba(0,96,226,.7)`） |
| 表格 | 表头 40，行高 36 / 44 | 表头 32，行高 32 / 40 |

深色模式下 affectUI 的浮层是 #1b1b1e，和我们的页面一个颜色，所以升到 #232326。
