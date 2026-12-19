# 和 shadcn/ui 逐项对照

2026-11-23 起，组件的细节完全照 shadcn/ui 还原（维护者要求）。**2026-12-16 起参照的是 shadcn 的 Base UI 版**（用户定）：结构看 `registry/bases/base/ui/*.tsx`，行为看 `@base-ui/react` 1.9 的源码；Radix 版（`bases/radix`、`new-york-v4`）不再参照，下表凡是原来照 Radix 写的都已按 Base UI 重核（Progress、ScrollArea、日历的翻月按钮三处 Radix 和 Base UI 不同；Progress 和日历已改，ScrollArea 维护者定暂不改）。允许保留的偏差只有三类，原因写在 [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md)「和 shadcn 的偏差」一节：

- **A 边缘**：弹层、卡片、对话框用 `shadow::popover()` / `frame()` / `dialog()`，代替 `ring-1 ring-foreground/10` 加 `shadow-*`。
- **B 圆角**：R 是 12（Vega 10）；档位是我们的加减法（R − 4 / − 2 / 0 / + 4 / + 8），shadcn 现行 `globals.css` 是乘法（×0.6 / 0.8 / 1 / 1.4 / 1.8），R = 10 时相同、R = 12 时差 0.4–1.6，留给维护者定（DESIGN_SYSTEM.md「圆角」）；macOS 上画成连续圆角（补丁 0047）。下表「shadcn」一列的圆角是 R = 10 时的值，「我们」一列是 R = 12 时的值。
- **C GPUI 限制**。

来源：`shadcn-ui/ui` @ `e6e247e8`（原来是 `bfa64ff`）。
- `.cn-*` 指 `apps/v4/registry/styles/style-vega.css` 里的类（尺寸、状态）。
- 颜色看 `style-nova.css` 和 `registry/themes.ts` 的 Neutral；圆角档位看 `globals.css`。
- 结构看 `registry/bases/base/ui/*.tsx`（shadcn 的 Base UI 版）。
- 行为照 Base UI（`@base-ui/react` 1.9）：组件源码里没写的默认值，以 Base UI 包里的源码为准，不凭文档或印象。

「处理」一列：**一致**（本来就一样）、**改**（这次改成 shadcn 的样子）、**保留 A / B / C**（允许的偏差）、**新增**（shadcn 有、我们原来没有，这次补上）、**我们的**（shadcn 没有对应的东西，不算偏差）。

## Button（`src/design/button.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 圆角 | `.cn-button` rounded-md（8） | 10 | 一致（R 保留 B） |
| 字号 | text-sm（14） | 14 | 一致 |
| 字重 | font-medium（500） | 400 | 保留（维护者 2026-12-16 定：按钮、标签、徽章、分段继续 400） |
| 不可用 | `disabled:opacity-50` | 整体 50% | 一致 |
| 按下 | `active:not-aria-[haspopup]:translate-y-px` | 按下时下移 1pt（菜单触发器 `selected` 时、调用方绝对定位时不移） | 改（新增） |
| 图标颜色 | `[&_svg]` 继承 `currentColor` | 和文字同色 | 改（原来是 `muted-foreground`） |
| 图标尺寸 | `size-4`；xs / icon-xs `size-3` | 16；带文字的 Xs 12，只有图标的 Xs（icon-xs）16 | 维护者 2026-11-24：icon-xs 的 12 在侧栏、关闭 × 等处又小又细，回到应用原来的 16 |
| 焦点环 | `focus-visible:ring-3 ring-ring/50`，所有变体 `border-transparent` 聚焦时 `border-ring` | 3pt `ring/50` 空心框（`focus::ring`），所有变体都有透明 1px 边，聚焦时变 `ring` | 一致；画法保留 C（空心框，见 DS） |
| destructive 焦点 | `focus-visible:border-destructive/40 ring-destructive/20`（深色 /40） | 同（`focus::Tint`） | 改（原来用普通的 ring 色） |
| 出错 | `aria-invalid:border-destructive ring-3 ring-destructive/20`（深色边 /50、环 /40） | `.invalid(bool)` | 新增 |
| 键盘 | 原生 `<button>`：↩ 按下时点，空格松开时点（Base UI `useButton`） | `Button::on_click`：↩ 在按下时点，空格照 GPUI 在松开时点 | 改（原来两个键都在松开时） |
| 过渡 | `transition-all` | 直接切换 | 保留 C（见 DS「悬停、焦点、选中没有 150ms 过渡」） |
| default 变体 | `.cn-button-variant-default` bg-primary，悬停 primary/80 | 同 | 一致 |
| outline | `border-border bg-background hover:bg-muted`，深色 `bg-input/30 border-input hover:bg-input/50`，`aria-expanded:bg-muted`，shadow-xs | 同 | 一致 |
| secondary | bg-secondary text-secondary-foreground，悬停 secondary 混 5% foreground | 同 | 改（字色原来是 `foreground`） |
| ghost 悬停 | `hover:bg-muted`，深色 `hover:bg-muted/50` | 同 | 改（原来是 `accent_hover`） |
| ghost 在用 | `aria-expanded:bg-muted`；按下的 Toggle `aria-pressed:bg-muted` | `selected` → `muted` | 改（原来是 `accent`） |
| ghost 在深色弹层上 | muted / muted/50（弹层 #171717 上看得见） | 悬停 白 6%（`accent_hover`），在用 `accent` #404040 | 保留 C：我们的深色弹层 #262626 就是 `muted`，muted 画上去看不见；在弹层、对话框、卡片里（`base::raised()`）提一档 |
| ghost 在侧栏行上 | SidebarMenuAction、SidebarGroupAction `hover:bg-sidebar-accent`，和行的悬停（SidebarMenuButton `hover:bg-sidebar-accent`）同色 | 侧栏行里的「…」「+」、我的文档标题的批量和「+」：悬停和在用都是 `background`（`Button::on_wash`） | 保留 C（2026-11-25）：毛玻璃侧栏上行的悬停是黑 4.5%（浅色约 234），`muted`（245）或 accent 叠上去比行亮一点、又比周围的侧栏底（约 247）暗，看不出层次、显得发灰；`background`（浅色纯白）在行上和侧栏底上都分得开 |
| destructive | bg destructive/10，悬停 /20；深色 /20、/30；字 destructive | 同 | 一致 |
| link | `text-primary underline-offset-4 hover:underline` | `ButtonVariant::Link` | 新增 |
| 尺寸 default | `.cn-button-size-default` h-9 gap-1.5 px-2.5，带图标那侧 pl-2 / pr-2 | 36、6、10，图标侧 8 | 改（图标侧原来也是 10） |
| 尺寸 sm | h-8 gap-1 px-2.5，图标侧 1.5；圆角 min(md, 10px) | 32、4、10，图标侧 6；8 | 改（图标侧） |
| 尺寸 xs | h-6 gap-1 px-2 text-xs，图标侧 1.5；圆角 min(md, 8px) | 24、4、8、12，图标侧 6；8 | 改（原来 px 6、字 14、图标 14） |
| 尺寸 lg | h-10 gap-1.5 px-2.5 | `ButtonSize::Lg` 40 | 新增 |
| icon / icon-sm / icon-xs / icon-lg | size-9 / 8 / 6 / 10 | 只给图标时方形：36 / 32 / 24 / 40 | 一致 |
| 工具栏 28 | 无（只有 24 和 32） | `ButtonSize::Tool` 28 | **保留**（维护者 2026-12-16 定，有意偏离）：应用里约 37 处默认 28 高（页头、侧栏、工具栏），不改到 32 |

## Popover（`src/design/menu.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 底色、字色 | bg-popover text-popover-foreground | `popover` / `foreground` | 一致（深色底色见颜色一节） |
| 圆角 | `.cn-popover-content` rounded-md | 10 | 一致（R 保留 B） |
| 内边距、间距 | p-4 gap-4 | `.padded()`：16、16 | 一致 |
| 字号 | text-sm | 14 | 一致 |
| 边缘 | ring-1 ring-foreground/10 shadow-md | `shadow::popover()` | 保留 A |
| 离触发器 | `sideOffset = 4` | 调用方定位 | 一致（调用方多用 4） |
| 对齐、宽度 | `PopoverContent` `align="center"`，`w-72`（288） | `design::Align` 加了 `Center`（`hang` 居中挂在触发器下）；`.padded()` 不给默认宽，调用方各自定宽 | 新增 `Center`；默认宽度不加：现有十几处 `.padded()` 都按内容定了宽，加默认 288 会把它们全撑开 |
| 焦点 | Base UI Popover 打开后焦点进弹层，关上回触发器，Esc 关，`modal` 默认 false | `.padded()` 自己不管焦点，带输入框的弹层由调用方聚焦输入框；菜单（`.menu()` 加 `.keyboard()`）照 Base UI Menu | 我们的（拿不准）：非菜单弹层多是取色、筛选这类鼠标操作的面板，统一移焦点要逐个改调用方的按键处理，这批没做 |
| 进场 | `data-open:animate-in fade-in-0 zoom-in-95 slide-in-from-*-2`，`duration-100` | `motion::Enter`：100ms 淡入、按方向 8 的位移；没有缩放、没有退场 | 改；缩放和退场保留 C |
| PopoverHeader / Title / Description | flex-col gap-1；font-medium；muted | 没有对应组件，调用方自己排 | 我们的（没用到） |

## DropdownMenu（`src/design/menu.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 内容圆角、内边距 | `.cn-dropdown-menu-content` rounded-md p-1 | 10、4 | 一致（R 保留 B） |
| 最小宽度 | min-w-32（128） | `.menu()` 128 | 改（新增） |
| 子菜单内容 | `.cn-dropdown-menu-sub-content` min-w-[96px] rounded-md p-1 shadow-lg | 子菜单也是 `Popover::menu()` | 一致；阴影保留 A |
| item 尺寸 | `.cn-dropdown-menu-item` gap-2 rounded-sm px-2 py-1.5 text-sm | 行高 32、圆角 8、左右 8、间距 8 | 一致（R 保留 B） |
| item 高亮 | `focus:bg-accent focus:text-accent-foreground`，`focus:**:text-accent-foreground` | 亮的行 `accent` 底，文字、图标、快捷键、说明都变 `accent-foreground` | 改（原来文字不变色） |
| item 图标 | `[&_svg]:size-4`，颜色继承 | 16，和文字同色 | 改（原来 `muted-foreground`） |
| item 不可用 | `data-disabled:opacity-50`，无指针事件 | 整行 50%，不亮 | 改（原来只把字和图标调淡） |
| destructive | `text-destructive`，高亮 `bg-destructive/10`（深色 /20），图标 destructive | 同 | 一致 |
| inset | `data-inset:pl-8` | `.inset()`：留 16 + 间距 8，等于 32；`MenuLabel::inset()` 同样左边 4 + 32 | 一致；label 的 inset 新增 |
| checkbox / radio item | `pr-8 pl-2`，指示 `absolute right-2`，CheckIcon `size-4` | 末尾 16 宽的位，✓ 16，和文字同色 | 改（✓ 原来 14） |
| label | `.cn-dropdown-menu-label` px-2 py-1.5 text-xs font-medium muted | 28 高、左 12（含菜单 p-1）、12 号 muted | 一致；字重保留 C |
| separator | `.cn-dropdown-menu-separator` bg-border -mx-1 my-1 h-px | 0.5pt，左右各收进 12，上下 4，`border` | 改（维护者 2026-11-24：细线、不顶到头） |
| shortcut | `.cn-dropdown-menu-shortcut` ml-auto text-xs tracking-widest muted，高亮时 accent-foreground | ml-auto、12 号、每个字后加 1.2pt 间距（0.1em），高亮时 `accent-foreground` | 改（原来没有字距、不变色）；字距用分字排开模拟，保留 C（GPUI 没有 letter-spacing） |
| sub-trigger | `.cn-dropdown-menu-sub-trigger`：`data-open:bg-accent text-accent-foreground`，chevron size-4 ml-auto 继承颜色 | `MenuItem::open(true)` 一直亮；chevron 16，和文字同色 | 改（新增 `.open()`；chevron 原来 14、muted） |
| 高亮规则 | Base UI（floating-ui `useListNavigation`）：同一菜单最多一行亮；指针离开所有行时都不亮（`onPointerLeave` 把 activeIndex 清成 −1）；键盘移动时键盘行亮 | 同 | 改（原来指针离开后会回到 `selected` 行） |
| 子菜单和兄弟行 | Base UI：指针移到兄弟行，子菜单关上 | 应用里本来如此；组件面板的演示改成这样 | 改（面板） |
| 进场 | `.cn-dropdown-menu-content` `fade-in-0 zoom-in-95`，按 side `slide-in-from-*-2`（8），`duration-100`；子菜单、右键菜单同 | `motion::Enter`：100ms CSS ease 淡入加 8 的位移，方向按打开时指针在哪一侧 | 改；缩放、退场保留 C（DESIGN_SYSTEM.md） |
| 点外面 | Base UI `Menu.Root` `modal` 默认 true（右键菜单也是；子菜单、悬停打开的不算）：外面一层看不见的遮挡，点外面只关菜单 | 带 `.keyboard(close)` 或 `.modal(close)` 的菜单在 prepaint 铺一层全窗口的 `BlockMouse` 命中区，点外面只跑 `close`，不落到下面；子菜单、斜杠 / @ 补全、which-key 不 modal | 改（原来点外面那一下会同时点到下面的东西） |
| 贴窗口边 | Base UI Positioner `collisionPadding` 5 | `menu::EDGE` 5 | 改（原来 8） |
| 上下、左右翻面 | Base UI 按量到的弹层尺寸翻面（side 和 align 都 flip） | `hang` 按调用方估的高度翻；左右不翻，由 `snap_to_window_with_margin` 推回 | 保留 C（DESIGN_SYSTEM.md「菜单按调用方给的高度翻面」） |
| 子菜单位置 | `DropdownMenuSubContent` `side="right" sideOffset=0 align="start" alignOffset=-3`：贴着行（压住父菜单 4），顶边比行高 3 | `SUB_GAP`（−4，离父菜单边）、`SUB_RISE`（3）：文档菜单、侧栏「下载」、新建的模板 / 导入、文件夹页排序、块菜单、右键菜单、画板偏好、组件库 | 改（原来离父菜单 4、顶边比行高 4） |
| 子菜单悬停打开 | Base UI `Menu.SubmenuTrigger` `delay` 100、`closeDelay` 0 | `sub_hover` / `sub_move`：指针在行上停 100ms（`SUB_DELAY_MS`）才开，离开立刻按指针所在的行处理 | 改（原来一碰就开） |
| 往子菜单走 | Base UI 1.9 `safePolygon({ blockPointerEvents: true })`：触发行和子菜单之间的槽，加离开点到子菜单近边两角的三角（子菜单比行矮时是四边形）；慢于 0.1px/ms 或在三角里停 40ms 就关；从反方向离开立刻关。1.9 没有 `requireIntent` 选项 | `menu::on_the_way` 按同样的公式（`POLYGON_BUFFER` 0.5），槽里不计时；`SLOW` 0.1、`REST_MS` 40；点击、按键立刻结束 | 改（原来是 Radix 的五点多边形加 300ms） |
| 触发器上的方向键 | Base UI `openOnArrowKeyDown`（右键菜单以外）：↓ 打开并聚焦第一行，↑ 打开并聚焦最后一行 | `menu::arrows_open`：文档「…」、侧栏行「…」、文件夹页「显示」、回收站天数 | 新增 |
| PageUp / PageDown | Base UI 菜单不处理 | 不处理 | 改（原来当 Home / End） |
| 字母跳转 | Base UI `TYPEAHEAD_RESET_MS` 500（`MenuRoot` 传给 `useTypeahead`，盖掉 floating-ui 的 750） | `menu::TYPEAHEAD_MS` 500 | 改（原来 1000，Radix 的值） |
| 单选 / 勾选行 | Base UI `Menu.RadioItem`、`Menu.CheckboxItem` `closeOnClick` 默认 false | 文件夹页「显示」菜单的视图、排序、方向、文件夹优先点了不关 | 改；Select 式的选择菜单（设置里的偏好、语言，字体、回收站天数、块类型）选了就关，它们对应 Base UI 的 `Select`（选完关） |
| 右键菜单位置 | `ContextMenuContent` `side="right" align="start" alignOffset=4 sideOffset=0`：左上角在指针 (x, y+4) | `menu::at_pointer`：侧栏、文件夹卡片和列表、标签页、回收站、评论、编辑器右键菜单 | 改（原来正好在指针上）；数据表和画板（Excalidraw 外壳例外）没改 |
| 两行（说明） | 无 | `.description()` | 我们的 |

## Input / Field、Select trigger、Textarea、Label（`src/design/field.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 高、圆角、左右 | `.cn-input` h-9 rounded-md px-2.5 py-1 | 36、10、10 | 一致（R 保留 B） |
| 边、阴影 | border-input，shadow-xs | 1px `input`，`shadow::xs()` | 一致 |
| 底色（浅色） | bg-transparent | 白 | 保留 C（GPUI 把阴影画在元素底下，透明底会透出 shadow-xs） |
| 底色（深色） | `dark:bg-input/30` | 同 | 一致；深色去掉 shadow-xs 也属 C（同上） |
| 焦点 | `focus-visible:border-ring ring-3 ring-ring/50` | `focused`：`ring` 边加 3pt `ring/50` 光晕，画成空心框 | 改（原来是扩散阴影，深色半透明底会把整个框染亮） |
| 出错 | `aria-invalid:border-destructive ring-3 ring-destructive/20`，深色边 /50、光晕 /40 | `.invalid(true)` | 新增 |
| 不可用 | `disabled:opacity-50`；Nova 另有 `disabled:bg-input/50`（深色 /80） | `input/50` 底（浅色铺在白底上，深色 `input/80`），再整体 50% | 改 |
| 过渡 | `transition-[color,box-shadow]`（Nova `transition-colors`） | 直接切换 | 保留 C（见 DS） |
| 占位 | `placeholder:text-muted-foreground` | `color::placeholder()` = muted-foreground | 一致 |
| select 尺寸 | `.cn-select-trigger` h-9 / h-8，gap-1.5，py-2 pr-2 pl-2.5 | 36 / 32，6，右 8、左 10 | 改（右边原来 10） |
| select 箭头 | `.cn-select-trigger-icon` size-4 muted | 16 muted | 改（原来 14） |
| select 悬停 | `dark:hover:bg-input/50`，浅色无 | 同 | 一致 |
| select 展开 | 无变化（焦点进了列表，触发器没有 ring） | `.open()` 不改外观 | 改（原来展开时画焦点环） |
| textarea | `.cn-textarea` rounded-md px-2.5 py-2 min-h-16 | 10、10 / 8（`area_px` / `area_py`）、最小 64 | 改（上下原来 10，没有最小高度；token 原来是一个 `area_pad`） |
| textarea 不可用、出错 | opacity-50；aria-invalid 同 input | `.disabled()`、`.invalid()` | 新增 |
| Label | `.cn-label` text-sm leading-none font-medium，不可用 opacity-50；`Field` 出错时 `text-destructive` | 14、行高 14、`.disabled()`、`.invalid()` | 改（行高原来 20）；字重保留 C |
| 标签到控件 | `.cn-field` gap-3（12） | `label_gap` 12 | 改（原来 8） |
| 字段之间 | `.cn-field-group` gap-7（28），嵌套的 gap-4（16） | `FieldGroup`：28，`.nested()` 16 | 新增（原来一律 16） |
| FieldError | `.cn-field-error` text-sm text-destructive | `FieldError` | 新增 |
| 说明文字 | `.cn-field-description` text-sm muted leading-normal | `Label::muted()`：14、行高 21 | 改（原来 12 号） |

## Checkbox、Radio、Switch（`src/design/control.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| checkbox | `.cn-checkbox` size-4 rounded-[4px] border-input shadow-xs，深色 input/30 | 16、4、同 | 一致 |
| checkbox 勾上 | bg-primary border-primary，指示 `[&>svg]:size-3.5` | primary，✓ 14 | 改（✓ 原来 12） |
| checkbox 半选 | Base UI Checkbox 有 `indeterminate`，shadcn 的 Base 版只画了 CheckIcon，没给半选的样子 | 实心加横杠 | 我们的 |
| radio | `.cn-radio-group-item` size-4 rounded-full border-input，深色 input/30，**无 shadow** | 同 | 改（原来有 shadow-xs） |
| radio 选中 | bg-primary border-primary，中心 `bg-primary-foreground size-2` | primary 实心，8pt `primary-foreground` 点 | 改（原来是 primary 圈加 primary 点） |
| switch 尺寸 | `.cn-switch` h-[18.4px] w-[32px]，透明 1px 边，thumb size-4 | 32 × 18.4，thumb 16，左右 1 | 改（原来高 18） |
| switch 阴影 | shadow-xs | `shadow::xs()` | 改（原来没有） |
| switch 颜色 | 开 primary，关 input（深色 input/80）；thumb background，深色关 foreground、开 primary-foreground | 同 | 一致 |
| 不可用 | opacity-50 | 50% | 一致 |
| 出错 | `aria-invalid:border-destructive ring-3 ring-destructive/20`（勾上时边仍是 primary） | `Checkbox` / `Radio` / `Switch` 的 `.invalid()` | 新增 |
| ↩ | Base UI 的 Checkbox、Radio 只认空格，↩ 交给外面的表单（Switch 两个键都切换） | `Focusable::space_only()`：↩ 不点它，对话框的默认动作照常 | 改（原来 ↩ 也切换） |
| RadioGroup | `.cn-radio-group` grid gap-3；方向键移到哪就选哪 | `RadioGroup`：竖排 12，自带 `Roving::picks` | 新增 |
| switch 滑动 | thumb `transition-transform` | 所有开关都 150ms 滑过去（`Switch::new(key, on)`） | 改（原来只有带 key 的滑） |
| switch sm | 24 × 14，thumb 12 | 没有 | 没用到，未加 |

## Tabs（`Segmented` / `Segment`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 列表 | `.cn-tabs-list` bg-muted rounded-lg p-[3px] h-9 | muted、10、3、36 | 改（高原来 32） |
| 触发器尺寸 | `.cn-tabs-trigger` h-[calc(100%-1px)] rounded-md px-2 py-1 gap-1.5，透明 1px 边 | 高 29、8、左右 8、6 | 改（原来铺满、圆角 7、左右 10） |
| 触发器文字 | text-foreground/60，深色 muted-foreground，悬停 foreground | 同 | 改（浅色原来 muted-foreground） |
| 选中 | bg-background text-foreground shadow-sm；深色 `border-input bg-input/30` | 同 | 改（深色原来是抬高的实色底、无边） |
| 不可用 | opacity-50 | `Segment::disabled()` | 新增 |
| 圆角嵌套 | 外 10、内 8（shadcn 不按「外 − 内边距」算） | 外 12、内 10（R = 12 的档位） | 改（原来按 10 − 3 = 7） |
| 图标加文字 | `has-data-[icon=inline-start]:pl-1.5` | 左 6 | 改（原来 8） |
| 焦点 | `focus-visible:border-ring ring-[3px] ring-ring/50 outline-1 outline-ring` | 边变 `ring` 加 3pt 环（1px outline 由这条边代替） | 改（原来边不变色） |
| 键盘 | Base UI `Tabs.List`：一组一个停靠点，`activateOnFocus` 默认关：方向键只移焦点，↩ / 空格选 | `Segmented::new(id)` 都套一层 `Roving`，不 `picks` | 改（原来照 Radix 自动激活；没命名的每段一个停靠点） |
| line 变体 | 透明底，选中的一段下面 2px `foreground` 横线 | `Segmented::line()` | 新增 |

## Badge、Kbd（`src/design/badge.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 尺寸 | `.cn-badge` h-5 gap-1 rounded-4xl px-2 py-0.5 text-xs，透明 1px 边 | 20、4、胶囊、8、12 | 改（间距原来 2，没有透明边） |
| 字重 | font-medium | 400 | 保留（维护者 2026-12-16 定） |
| 变体 | default / secondary / outline / destructive / ghost / link | `Badge::primary`（default）、`secondary`、`outline`、`destructive` | 新增三种；ghost、link 没用到，未加 |
| 宽度 | `w-fit`，不限宽 | 不限宽；要收住的调用方自己加 `max_w`（数据表的选项、关联、正文属性里的选项、搜索的标签 180） | 改（原来组件里写死 180） |
| secondary 字色 | secondary-foreground | `color::secondary_foreground()` | 改（原来 foreground） |
| 末尾图标 | `has-data-[icon=inline-end]:pr-1.5`，`[&>svg]:size-3` 继承颜色 | `.closable()`：右 6，× 12，和文字同色 | 改（原来右 3、× 放在 14 的格里、muted） |
| 选项颜色 | 无 | `chip` | 我们的 |
| Kbd | `.cn-kbd` bg-muted muted h-5 min-w-5 gap-1 rounded-sm px-1 text-xs | 同 | 一致；字重保留 C |
| KbdGroup | gap-1 | 4；连按之间加 → | 一致；→ 是我们的 |

## Dialog、AlertDialog（`src/design/dialog.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 内容 | `.cn-dialog-content` bg-popover gap-6 rounded-xl p-6 text-sm，sm:max-w-md | popover、24、16、24、14 号，默认宽 448 | 改（新增默认宽度） |
| 边缘 | ring-1 ring-foreground/10 | `shadow::dialog()` | 保留 A |
| 遮罩 | `.cn-dialog-overlay` bg-black/10，backdrop-blur-xs | 黑 10%，没有模糊 | 改（深色原来 40%）；模糊保留 C（GPUI 没有背景模糊） |
| header | `.cn-dialog-header` gap-2 | 8 | 一致 |
| title | `.cn-dialog-title` leading-none font-medium（字号继承 text-sm） | 14、行高 14 | 改（原来 16 / 20）；字重保留 C |
| description | text-sm muted | 同 | 一致 |
| footer | flex-row justify-end gap-2 | 调用方排，统一 gap 8 靠右 | 一致 |
| 关闭 × | `showCloseButton = true`：Button ghost icon-sm（32，圆角 min(md,10)），`absolute top-4 right-4`，XIcon 继承颜色 | `.closable()`：`Button::ghost` Sm 32，距上、右 16，× 16 用 foreground | 改（原来 28、距边 20、muted、悬停 accent_hover） |
| 哪些带 × | Dialog 默认带；AlertDialog 不带；CommandDialog 默认 `showCloseButton = false` | 移动到、导出 Markdown、文档信息、倒计时带；确认框、强制更新（AlertDialog）不带；搜索（CommandDialog）不带 | 一致（`Dialog::alert` 忽略 `closable`） |
| AlertDialog 内容 | `.cn-alert-dialog-content` gap-6 rounded-xl p-6，sm:max-w-lg | `Dialog::alert`：同 Dialog，默认宽 512 | 新增 |
| AlertDialog header | `.cn-alert-dialog-header` gap-1.5，sm 以上靠左 | 6，靠左 | 新增 |
| AlertDialog title | `.cn-alert-dialog-title` text-lg font-medium | 18、行高 28 | 新增；字重保留 C |
| AlertDialog footer | flex-col-reverse gap-2 sm:flex-row sm:justify-end；Cancel（outline）在前，Action（default）在后 | 调用方：取消（outline）在前、动作在后，靠右；`dialog::footer_buttons` 照 shadcn 在窗口窄于 640 时竖排、主按钮在上 | 一致；`footer_buttons` 新增 |
| AlertDialog 小号、窄窗口 | `size="sm"`：max-w-xs（320），footer 两列 grid；窄于 640 时 header 居中 | `Dialog::small()`：320，标题说明居中，`footer_buttons(.., true, ..)` 两键等宽；窄于 640 时 AlertDialog 的 header 居中 | 新增 |
| 进场 | 遮罩 `fade-in-0`、内容 `fade-in-0 zoom-in-95`，`duration-100` | 遮罩和卡片都 100ms 淡入 | 改；缩放、退场保留 C |
| 打开时的焦点 | Base UI `initialFocus` 默认是弹层里第一个可聚焦的元素（`createDefaultInitialFocus`；触摸打开时是弹层本身），AlertDialog 即排在前面的「取消」 | 危险操作落在「取消」，其他落在动作按钮上（`Button::autofocus`） | 我们的（拿不准）：和下一行的 ↩ 是一套：焦点在「取消」上时 ↩ 点取消，非危险的确认（新建文件夹、迁移）就没法 ↩ 直接确定 |
| ↩ 执行默认按钮 | Base UI 没有，↩ 只点焦点所在的按钮 | `Dialog::keys(.., enter)`：焦点不在按钮上时 ↩ 执行默认动作（危险操作是取消） | 我们的（拿不准）：输入框里打完名字直接 ↩ 确定是桌面应用的习惯，原生 macOS 面板也这样；要不要去掉由维护者定 |

## Card、Item、Separator（`src/design/card.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| card 底色、圆角 | `.cn-card` bg-card rounded-xl text-sm | card、16、14 号 | 一致（R 保留 B） |
| card 边缘 | ring-1 ring-foreground/10 shadow-xs | `shadow::frame()` | 保留 A |
| card 内边距 | `py-(--card-spacing) gap-(--card-spacing)`，`--card-spacing` 24，`size="sm"` 16 | `Card::padded()`：上下 24、间距 24；`.small()` 16。不调用时没有内边距：设置分组是 Item 的列表外壳，等于 shadcn 的 `Card className="py-0 gap-0"`，行距由 Item 自己的 px-4 py-3.5 给 | 改（新增 `padded`；原来写的是「拿不准」） |
| CardHeader / Title / Description | `gap-1 px-(--card-spacing)`；title `text-base leading-normal font-medium`（sm 时 text-sm）；description text-sm muted | `CardHeader::new(标题).description(..)`：左右 24、间距 4、16 / 24 中等字重（`.small()` 14）、说明 14 muted | 新增 |
| CardContent / CardFooter | `px-(--card-spacing)`；footer 再加 `flex items-center` | `CardContent::new()`、`CardFooter::footer()`：左右 24（`.small()` 16） | 新增 |
| CardAction | `col-start-2 row-span-2 self-start justify-self-end` | 没有 | 没用到，未加 |
| card 裁切 | `overflow-hidden` | 不裁 | 一致：GPUI 只按矩形裁切，卡片里没有贴到圆角的子元素 |
| item 尺寸 | `.cn-item-size-default` gap-3.5 px-4 py-3.5 | 14、16、14 | 一致 |
| item 换行 | `flex-wrap`，两个方向都是 gap-3.5 | 控件折到下一行时也离文字 14；手机上 `stacked` 同样 14 | 改（原来 10） |
| item 内容 | `.cn-item-content` gap-1 | 4 | 一致 |
| item 标题 | `.cn-item-title` text-sm leading-snug font-medium，`line-clamp-1` | 14、行高 19.25、一行放不下加省略号 | 改（原来不截断）；字重保留 C |
| item 说明 | `.cn-item-description` text-sm leading-normal muted，`line-clamp-2` | 14、行高 21、muted，不截断 | 我们的：说明是设置项对自己的全部解释（例如「使用统计」那条三行，讲只发计数、不含个人信息），设置页没有别的地方能看到被截掉的部分，所以不截 |
| item 圆角、边 | rounded-md，透明 1px 边 | 无（卡片里的行，靠 Separator 分开） | 一致（default 变体边是透明的） |
| item 之间 | `ItemGroup` gap-4，`ItemSeparator` my-2 | 设置卡片里 Item 之间放 `Separator`（shadcn 的 Separator，没有外边距），不留间距 | 一致：用的是 Separator 不是 ItemSeparator，卡片就是一张连续的列表 |
| item 最小高 | 无 | 无（原来的 `item_h` 48 没人用，删了） | 改 |
| item 文字块最小宽 200 | 无 | `flex_basis(200)` | 我们的（#624：手机上控件太宽时放到下一行，不把文字挤成一字一行） |
| separator | `.cn-separator` bg-border h-px / w-px | 同 | 一致 |

## Calendar（`src/design/calendar.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 内边距、格子 | `.cn-calendar p-3`，`--cell-size` 32，`--cell-radius` rounded-md | 12、32、10 | 一致（R 保留 B） |
| 翻月按钮 | `buttonVariant="ghost"`，`size-(--cell-size)` 32 方形，chevron size-4 | `Button::ghost` Sm 32 方形，16 的 chevron | 改（原来是 Radix 版的 outline 28） |
| 标题行 | `month_caption h-(--cell-size)` 32；caption `text-sm font-medium` | 32；14 中等字重 | 改（原来 28；`calendar::H` 跟着改） |
| 标题和表格、周之间 | `month gap-4`；`week mt-2` | 16；8 | 一致 |
| 星期头 | `text-[0.8rem]` muted `font-normal` | 12.8、muted | 一致 |
| 日期 | DayButton：Button ghost `size="icon"`，`text-sm font-normal` | 14 | 一致 |
| 选中 | `bg-primary text-primary-foreground` | 同 | 一致 |
| 今天 | `today: bg-muted text-foreground` | `muted` 底、`foreground` 字；深色弹层上 `accent` | 改（原来 `accent` 底、`accent-foreground` 字）；弹层上提一档保留 C |
| 悬停 | ghost 的 `hover:bg-muted`，深色 `hover:bg-muted/50` | 同 ghost 按钮（`toolbar::ghost_fills`）；深色弹层上白 6% | 改（原来一律 `accent`）；弹层上提一档保留 C |
| 其他月份 | `outside: text-muted-foreground` | 同 | 一致 |
| 固定 6 周 | 默认不固定 | 固定（`fixedWeeks`） | 我们的：弹层高度不随月份跳 |
| 键盘 | react-day-picker：日期格一个 Tab 停靠点，方向键走日期（走到别的月就翻月），PageUp / PageDown 换月（⇧ 换年），Home / End 到一周两头，↩ / 空格选；聚焦的日期 `ring-[3px] ring-ring/50` | 同；焦点环画在聚焦的那一天上 | 新增（原来只有鼠标） |

## Progress、Avatar、Spinner、Alert（`src/design/status.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| progress 轨道 | `.cn-progress-track` h-1.5 rounded-full **bg-muted**（Base UI 版；Radix new-york 是 h-2 bg-primary/20） | 6、胶囊、`muted`；深色卡片、弹层上 `accent` | 改（原来照 Radix：8、`primary/20`）；深色提一档保留 C（`muted` 就是那里的底色） |
| progress 指示 | `.cn-progress-indicator` bg-primary h-full transition-all，轨道 overflow-x-hidden 裁成圆头 | `primary`；每段自己是胶囊（至少和高一样宽）；`.id()` 时 400ms 缓动 | 一致；胶囊画法是 C（GPUI 不按圆角裁切），400ms 是我们的（进度一直在动） |
| progress 第二段 | 无 | `.then(v)`：`primary/45` | 我们的（云空间的历史版本） |
| ProgressLabel / Value | text-sm font-medium；muted text-sm tabular-nums ml-auto | 没有，调用方自己排 | 没用到，未加 |
| avatar 尺寸 | `.cn-avatar` size-8，sm 6，lg 10 | 默认 32，`.sized()` | 一致 |
| avatar 描边 | `after:border after:border-border mix-blend-darken`（深色 lighten） | 1pt：占位和深色下 `border`，照片上黑 10%，有色头像不画 | 改（原来没有）；混合模式保留 C |
| avatar 占位 | `.cn-avatar-fallback` bg-muted text-muted-foreground，text-sm（sm 时 text-xs），常规字重 | `muted` 底、`muted-foreground` 字、常规字重；28 及以上 14，更小 12 | 改（原来 `foreground` 字、中等字重、40 用 16、小的按直径的 0.45） |
| avatar 有色 | 无 | `.tinted(名字)`：chip 颜色 | 我们的（评论里分人，照飞书） |
| spinner | lucide Loader2，`size-4 animate-spin`，颜色 currentColor | `sync-ring` 3/4 圆弧，一秒一圈；尺寸由调用方给（各处都给了）；默认 `muted-foreground` | 一致；颜色保留 C（GPUI 的 svg 不继承文字颜色，见 DS） |
| alert 外框 | `.cn-alert` rounded-lg border px-4 py-3 text-sm，default bg-card | 12、1pt `border`、16 / 12、`card`、14 | 一致（R 保留 B） |
| alert 图标 | svg size-4，`gap-x-2.5` | 8pt 琥珀 `StatusDot`，间距 10 | 我们的：这个点就是「需要你处理」的标记 |
| alert 标题、说明 | `grid gap-0.5`；title font-medium，description text-sm muted，都是 text-sm 的行高 20 | 间距 2、行高都是 20 | 改（原来间距 4、行高 19.25 / 21） |
| alert 操作 | `AlertAction absolute top-2.5 right-3`，有操作时内容 `pr-18` | 操作按钮放在文字右边一列，上移 2、右移 4，落在离上 10、右 12 的位置；文字让出这一列的实际宽度，窄到放不下时整列换到文字下面 | 改（原来排在说明下面）：我们的按钮常有两个（云同步的修复按钮），固定的 `pr-18` 让不出 |
| alert destructive | `text-destructive`，说明 destructive/90 | 没有 | 没用到，未加 |

## Sonner（`Toast`，`src/design/toast.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 圆角 | `.cn-toast` rounded-2xl（R × 1.8，R = 10 时 18） | 20（`toast_r` = R + 8，R 12；乘法会是 21.6） | 改（原来 10）；数值随 R 和档位算法保留 B |
| 底色、字色 | `--normal-bg: popover`，`--normal-text: popover-foreground` | 同 | 一致 |
| 边缘 | `--normal-border: border` 1px，Sonner 自带 `0 4px 12px #0000001a` | `shadow::popover()` | 保留 A |
| 内边距、间距、字号、宽 | Sonner：padding 16，gap 6，13px，宽 356 | 16、6、13、356 | 改（原来上下 12、间距 8、14 号、自适应宽） |
| 图标 | Lucide CircleCheck / Info / OctagonX，size-4，继承文字颜色（没开 richColors，出错也不是红色） | 同（`circle-check`、`info`、`octagon-x`） | 改（原来是实心圆里挖出 ✓ / ×，出错是红色） |
| 位置 | Sonner 默认 `bottom-right`，offset 24 | 桌面右下，离右、下各 24；手机顶上 | 改（原来底部居中） |
| 进出 | 进来 `translateY(100%)` 加淡入，离开反着走，400ms | `motion::Enter` 整条位移加淡入，0.4s；离开时同一条倒着走 | 改（原来只有最后 0.3s 淡出） |
| 收起时后面几条 | 每层上移 `gap`（14）、`scale(1 − 0.05 i)`，露出 14 − 高 × 2.5% | 同（外层上移 14 i，里层按前一条的高度上下各收 2.5% i、左右各收 356 × 2.5% i） | 改（原来每层露出 10、左右收 9、高度不缩） |
| 展开、收起过渡 | transform、height 400ms | 直接到位 | 保留 C（DESIGN_SYSTEM.md） |
| 行高 | `[data-title]` 1.5（19.5），`[data-description]` 1.4（18.2） | 19.5、18.2 | 改（原来都是 20） |
| 截断 | 不截断 | 不截断 | 改（原来最多 3 行加省略号） |
| 关闭按钮 | `translate(-35%, -35%)`，20 宽即伸出 7 | 伸出 7 | 改（原来 6） |
| 滑动关闭 | 按位置方向拖过 45（`SWIPE_THRESHOLD`）就关 | 桌面按住往下或左右拖过 45 关最前一条；卡片不跟手 | 改（新增）；跟手的位移没做 |
| 页面不可见 | `document.hidden` 时暂停计时 | 窗口不在前台时所有计时暂停 | 改（新增） |

## Tooltip（`src/ui.rs` 的 `Tooltip`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 颜色 | `bg-foreground text-background` | 同 | 一致 |
| 尺寸 | `.cn-tooltip-content` rounded-md px-3 py-1.5 text-xs gap-1.5 | 10、12、6、12 号 | 一致（R 保留 B） |
| 箭头 | `.cn-tooltip-arrow` size-2.5 旋转 45°、rounded-[2px]，伸出约 5 | 宽 10、伸出 5 的三角，尖端略平 | 一致 |
| 离触发器 | `TooltipContent` `sideOffset=4`（Base UI 量气泡本体，箭头另外伸出约 5，尖碰到触发器） | 4（`TIP_GAP`，网页版共用） | 改（原来 10，照的是 Radix 的算法） |
| 贴窗口边 | Base UI `collisionPadding` 5 | 5（`TIP_EDGE`） | 改（原来 0） |
| 进场 | `.cn-tooltip-content` `fade-in-0 zoom-in-95 slide-in-from-*-2`，没写时长（tw-animate 默认 150ms） | 150ms 淡入加 8 的位移，从触发器那一侧来 | 改；缩放、退场保留 C |
| 键盘聚焦 | Base UI 触发器 `:focus-visible` 时也打开 | Tab 到触发器（焦点环亮着）时气泡照样出来，指针在上面时以指针的为准 | 改（新增） |
| 指针移到气泡上 | Base UI `disableHoverablePopup` 默认 false：指针移到气泡上时留着 | 离开触发器就消失 | 拿不准、没改：GPUI 的 `hoverable_tooltip` 离开触发器后固定等 500ms 才关（vendor gpui `elements/div.rs` 的 `HOVERABLE_TOOLTIP_HIDE_DELAY`），不分指针是不是在往气泡走；要照 Base UI 做得改 vendor 的这段 |
| 快捷键 | 气泡里放 `Kbd`（`bg-background/20`，深色 /10，`rounded-sm`），气泡 `has-data-[slot=kbd]:pr-1.5` | `TipExt::tip`、`doc_tip` 的快捷键画成键帽放在文字后面，右内边距 6 | 改（原来是全角括号里的文字） |
| 延迟 | TooltipProvider `delayDuration = 0` | 0（`tooltip_show_delay`） | 改（原来 GPUI 默认 500ms） |
| 最大宽度 | max-w-xs，自动换行 | 不自动换行，调用方用 `\n` 分行 | 保留 C（气泡在 GPUI 的 tooltip 视图里按行量宽定位，没有自动换行的测量） |

## 颜色（`src/design/mod.rs` 的 `color`）

| token | shadcn Neutral | 我们 | 处理 |
|---|---|---|---|
| foreground、muted-foreground、primary、secondary、muted、border、input、ring、destructive（浅、深） | themes.ts | 同 | 一致 |
| popover / card（深色） | oklch(0.205) #171717 | #262626 | 保留 C：我们深色页面 #1c1c1c 比它还亮 |
| accent（深色） | oklch(0.269) #262626 | #404040 | 保留 C：画在 #262626 弹层上 |
| accent_hover | 无 | 深色白 6%，只用在深色弹层上的 ghost 悬停 | 保留 C（同 ghost 那一行） |
| secondary-foreground | oklch(0.205) / oklch(0.985) | `secondary_foreground()` | 新增 |
| 遮罩 | black/10 | 黑 10% | 改（深色原来 40%） |
| secondary 悬停 | `color-mix(in oklch, var(--secondary), var(--foreground) 5%)`：#e7e7e7 / #2f2f2f | `secondary_hover()` 同 | 改（原来在 HSL 亮度上混，#e9e9e9 / #313131） |
| 不可用的字 | 没有这个色：控件整体 `opacity-50`，字就是 `foreground` 的 50% | `disabled()` = `foreground` 50% | 改（原来 `muted-foreground` 的 50%，比 shadcn 的不可用更淡） |
| sidebar-* | `sidebar`、`sidebar-foreground`、`sidebar-primary(-foreground)`、`sidebar-accent(-foreground)`、`sidebar-border`、`sidebar-ring` | 同名函数，取侧栏实际在用的值（`theme.rs` 的窗口底、侧栏文字、选中行、改名框的边），不是 shadcn 的值 | 新增名字；取值是我们的（侧栏直接铺在窗口背景上，CLAUDE.md 产品原则） |
| chart-1 … chart-5 | neutral：oklch 0.87 / 0.556 / 0.439 / 0.371 / 0.269，浅深相同 | `chart_1()` … `chart_5()` 同 | 新增（还没有调用方） |

## Toggle、ToggleGroup、ButtonGroup、Toolbar（`src/design/toolbar.rs`，2026-11-23 第 1d 批）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| toggle 尺寸 | `.cn-toggle-size-default` h-9 min-w-9 px-2.5；sm h-8 min-w-8 px-2.5；lg h-10 min-w-10 | `ToggleSize::{Default, Sm, Lg}`：36 / 32 / 40，左右 10；只有图标时 36 宽 | 新增 |
| toggle 带图标和文字 | `has-data-[icon=inline-start]:pl-2`（sm pl-1.5），gap-1 | 图标侧 8（sm 6），间距 4 | 新增 |
| toggle 圆角、字号 | `.cn-toggle` rounded-md text-sm | 10、14 | 新增 |
| toggle 字重 | font-medium | 400 | 保留 C |
| toggle 悬停 | `hover:bg-muted hover:text-foreground` | `muted`；深色弹层上 `accent_hover` | 新增；弹层上提一档保留 C（同 1c 的 ghost） |
| toggle 按下 | `aria-pressed:bg-muted` | `.pressed(true)`：`muted`；深色弹层上 `accent` | 新增；同上 |
| toggle 图标 | `[&_svg]:size-4`，继承颜色 | 16，foreground | 新增 |
| toggle outline | `border-input hover:bg-muted border bg-transparent shadow-xs` | 1px `input`、shadow-xs；浅色铺 `background` | 新增；浅色铺底保留 C（GPUI 把阴影画在元素底下，同输入框） |
| toggle 不可用 | `disabled:opacity-50` | 50% | 新增 |
| Toggle 默认尺寸 | `size` 默认 `"default"`（h-9） | `Toggle::new` 是 Default；工具条用 `Toggle::tool`（sm） | 改（原来 `new` 就是 sm），画出来不变 |
| ToggleGroup 间距 | `spacing`（默认 2 = 8；文字格式示例用 1 = 4） | 默认 8；工具条显式 `.spacing(TOOLBAR_GAP)`（4） | 改（原来默认 4），画出来不变 |
| ToggleGroup 连成一组 | `spacing=0`：每项 px-2、`shadow-none`，整组 `shadow-xs` | 同 | 改（原来每项 10、各带阴影） |
| ToggleGroup / Tabs 方向键 | Base UI 默认 `orientation="horizontal"`，只认 ← →；RadioGroup ↑↓←→ 都认 | `Roving::across`：ToggleGroup、分段控件只认 ← → Home End；RadioGroup、设置导航仍是四向 | 改 |
| ButtonGroup | 无间距；`[&>*:not(:first-child)]:rounded-l-none border-l-0`，`[&>*:not(:last-child)]:rounded-r-none` | `ButtonGroup`：同 | 新增 |
| ButtonGroupSeparator | `.cn-button-group-separator` bg-input，self-stretch，竖的上下 my-px | 1px `input`，self-stretch，上下各 1 | 新增 |
| Toolbar 外壳 | 无此组件；按 Popover：bg-popover rounded-md p-1，ring + shadow-md | `Toolbar`：popover 底、10、内边距 4、高 40；`shadow::popover()` | 我们的（拼法）；边缘保留 A |
| 工具条里的按下、展开 | Toggle `aria-pressed`、Button `aria-expanded`：bg-muted，无阴影 | 同；原来按下的工具是 `accent` 底，下拉箭头开着时翻成朝上 | 改（箭头不再翻转：shadcn 的触发器箭头不变） |
| 工具条按钮尺寸 | Toggle sm 36 × 32；Button icon-sm 32；带箭头的 sm 按钮 pl-1.5 pr-1.5 | 同（下拉触发器 48、分体 A▾ 64） | 改（原来 24 高的 Xs 按钮、18 的图标、间距 8、内边距 8） |
| 下拉箭头 | lucide ChevronDown size-4，继承颜色 | `chevron-down` 16，foreground | 改（原来 12 的 caret，muted） |
| 块手柄 | `ButtonGroup` + `Button variant="outline" size="icon-xs"`（24 方形，圆角 min(md, 8)，图标 size-3） | 一个 outline 按钮（维护者 2026-11-24：不画两段之间的接缝）：1px 边、`background` 底、shadow-xs、圆角 8、图标 12；悬停 outline 的悬停色；菜单开着 `muted` | 改（原来 1px `line_border`、圆角 6、悬停和开着都是 `handle_active`、图标 14） |
| 块手柄尺寸 | 24 × 48（两个 icon-xs） | 26 高，42 宽（24 + 18），空行 + 28 宽 | 保留 C：编辑器按这些固定尺寸摆手柄（和首行垂直居中、表格手柄在列选择条那一行） |
| 块手柄悬停 | 每个按钮各自悬停 | 两半一起亮 | 我们的：整块是一个控件（按下就是拖动或开菜单），不分左右 |

## 滚动条（`src/design/scroll.rs`：应用里每一处滚动条同一个样子）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 占位 | ScrollArea 的滚动条浮在内容上，不占宽度，会压住行的右端 | 框内容超高时，右边让出一条通道（`ScrollBar::room`：滑块 1 + 7，再离内容 4），显示、藏起都留着，内容不左右跳；定宽的菜单整体加宽这一条，行的宽度不变；本来就离右边够远的（侧栏 14、设置页 32）不加 | 有意不同：用户 2026-11-25「滚动条会和菜单里面的元素重叠……hover 区域被挡住了一部分，这个不对」 |
| 出现 | Base UI：`ScrollArea.Scrollbar` 只在内容超高时渲染（`keepMounted` 默认 false，`hiddenState`）；shadcn 的 Base 版（`scroll-area.tsx`、`.cn-scroll-area-scrollbar`）没有按 `data-hovering` / `data-scrolling` 藏的类，所以超高时一直显示 | `ScrollBar`（菜单、弹层、侧栏、设置等跟着 `ScrollHandle` 的框）：指针在框上、滚动中、拖动中显示，离开 600ms 后藏；触屏上首次出现闪 1 秒 | 保留（维护者 2026-12-16 定：暂时不改成一直显示） |
| 出现（页面、宽表格、标签栏） | 这些在网页里是原生的 `overflow`，不是 ScrollArea：macOS 的 overlay 滚动条滚动时出现 | 文档页（`editor/scrollbar.rs`）、数据表网格（`Thumb`）、标签栏：仍是指针在上面或滚动时显示，600ms 后藏（`Fade`、`HIDE`） | 一致（对应原生滚动条，不是 ScrollArea） |
| 显隐 | 直接切换 | 出现时 150ms 淡入；页面等原生滚动条那几处淡入淡出 | 有意不同（总控 2026-11-25 要的淡入淡出） |
| 宽度 | 条 w-2.5（10），p-px，透明 border-l：滑块 7 | 滑块 7，条 10 接指针 | 一致；shadcn 没有悬停加粗，也不加 |
| 最短滑块 | Base UI `MIN_THUMB_SIZE` 16 | `scroll::MIN` 24 | 保留（和上面「出现」一起暂不改） |
| viewport 焦点 | `ScrollArea.Viewport` 超高时 `tabIndex=0`，`focus-visible:ring-[3px] ring-ring/50` | 滚动的框不进 Tab 顺序，没有焦点环 | 没改：`ScrollBar` 只是挂在调用方框里的一条滚动条，框本身是调用方的 `div`（三十多处），要接焦点得逐个改调用方的框，这批没做 |
| 留白 | p-px：四周 1，上下贴到框的两端，圆角容器靠裁切 | 侧边 1；上下各让出整个圆角再加 1（`ends_for(r) = r + 1`，方框 1），按所在面的实际圆角算（菜单 10、弹窗 16；顶端和底端可以不同，`ScrollBar::corners`），滑块到头也只走在直边上；贴着窗口角的框（文档页、设置页、主页列表、版本历史、记录面板）底端按窗口圆角让（`WINDOW_R`：macOS 18，Windows 8） | 有意不同：用户 2026-11-25「滚动条只能从直线的部分开始」。之前的 `ends_for` 只让圆头不出界（圆角 12 时 4.5），仍然伸进弧线 |
| 颜色 | thumb `bg-border`，rounded-full | 同（`thumb_color`） | 一致；页面、宽表格原来的 22% 黑和悬停加深去掉 |
| 悬停 / 拖动 | 没有变化（thumb 一直是 `bg-border`） | 悬停变深一档，按住拖动最深（浅色 `border` → `ring`，深色前景色 10% → 22% → 35%），150ms 过渡；拖动中指针移出滑块也保持最深，松手才回 | 有意不同：照浏览器滚动条（用户 2026-11-25：「拖住滚动的时候，它颜色会变深一点」） |
| 限高 | — | 按钮菜单上下都放不下时 `room` 限高、`Popover::fit` 滚动 | 新增 |
| 子面板 | — | 贴菜单右边（`pos.x + SLASH_W`，滚动时加上通道） | 改 |
| 覆盖范围 | — | 所有会滚动的框都用这一个滚动条（2026-11-27 盘点）：`ScrollBar` / `bar` / `bar_corners` 给跟着 `ScrollHandle` 的框（菜单、弹出层、侧栏、设置、搜索、版本历史、回收站、快捷键抽屉、首次启动页、「移动到」、导入列表、大纲、字体列表、倒计时和提醒的时间列表、画板的属性面板和帮助）；`Thumb` 给自己算位置和拖动的（数据表网格，它按自己的偏移滚，没有 `ScrollHandle`）；文档页和宽表格、代码块的横向条在 `editor/scrollbar.rs`，拖动跟手另写，颜色、淡入淡出和三档深浅取同一套（`thumb_tone`、`Fade`、`Tone`）。没有更细的变体：盘点里没有非细不可的地方 | 统一（用户 2026-11-26：「都统一成文档里面的那个样式」） |
| 内容高度 | — | 滚动条的 canvas 放在框中间、零大小：GPUI 把子元素的范围当内容高度，放在框顶会多算一个上内边距，放得下的菜单也能滚 4pt（侧栏右键菜单里铺满的量宽 canvas 同理多 8pt，已改成中间一条线） | 修 |

参考实现怎么做（2026-11-25 查证，按用户的规则取舍）：

- **shadcn / Radix ScrollArea**（2026-11-25 查的是 Radix 版，下面这条只作历史记录；Base UI 版的滚动条同样浮在 viewport 上，但超高就一直显示，见上表「出现」）：滚动条 `position: absolute`，`top: 0; right: 0; bottom: <corner>`，浮在 viewport 上，不占宽度，两端也不让圆角（[Radix scroll-area.tsx](https://github.com/radix-ui/primitives/blob/main/packages/react/scroll-area/src/scroll-area.tsx)）。`type` 有 `hover`（默认）、`scroll`、`auto`、`always`，`scrollHideDelay` 默认 600。shadcn 的条是 `w-2.5 p-px border-l border-l-transparent`，滑块 `rounded-full bg-border`（[scroll-area.tsx](https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/new-york-v4/ui/scroll-area.tsx)）。shadcn 的菜单反而不用 ScrollArea：DropdownMenuContent 是 `max-h-(--radix-dropdown-menu-content-available-height) overflow-y-auto … p-1`（[dropdown-menu.tsx](https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/new-york-v4/ui/dropdown-menu.tsx)），Select 用上下滚动按钮，Command 列表也是原生 `overflow-y-auto`。
- **macOS NSScroller**：两种样式，overlay（10.7 起）浮在内容上，legacy 占宽度（[NSScroller.Style](https://developer.apple.com/documentation/appkit/nsscroller/style)），跟着系统「显示滚动条」设置走（[preferredScrollerStyle](https://developer.apple.com/documentation/appkit/nsscroller/preferredscrollerstyle)）。`contentInsets` 只让出边框和「非 overlay 的滚动条」（[contentInsets](https://developer.apple.com/documentation/appkit/nsscrollview/contentinsets)）。`scrollerInsets` 把滚动条从框边往里收（[scrollerInsets](https://developer.apple.com/documentation/appkit/nsscrollview/scrollerinsets)），这是 AppKit 让两端离开圆角的办法。没找到 AppKit 专门处理圆角容器两端的文档。
- **浏览器**：`scrollbar-gutter: stable` 只对 classic 滚动条留槽，不管是否溢出都留；overlay 滚动条浮在内容上，这个属性无效（[MDN scrollbar-gutter](https://developer.mozilla.org/en-US/docs/Web/CSS/scrollbar-gutter)）。圆角容器里 `overflow` 不是 visible 时按弯曲的 padding 边裁切，滚动条两头被圆角切掉，规范建议给内容加 padding（[CSS Backgrounds 3 §corner-clipping](https://drafts.csswg.org/css-backgrounds-3/#corner-clipping)）。
- **GPUI Kit（gpui-component）**：条宽 16，滑块 6、悬停或拖动 8，四周 inset 4（两端也各让 4），最短 48；`ScrollbarMode` 有 `Scrolling`（默认）、`Hover`、`Always`；浮在 viewport 上不占位。菜单 `p_1` 加 `vertical_scrollbar`，可滚时不给右边加内边距，所以默认也压住悬停底色（[scrollbar.rs](https://github.com/longbridge/gpui-component/blob/9d70dc57d7152442855e0d4064e518d9dc238554/crates/base/src/scrollbar.rs)，[popup_menu.rs](https://github.com/longbridge/gpui-component/blob/9d70dc57d7152442855e0d4064e518d9dc238554/crates/component/src/menu/popup_menu.rs)）。

结论：四家都没有让滚动条避开行的悬停底色，shadcn 和 GPUI Kit 都直接叠在行上。用户的规则（不盖可交互内容、只走直边）和这些参考有冲突，我们照用户的规则：占位学 legacy 滚动条和 `scrollbar-gutter`，只在溢出时留，留了就不随显隐变；两端学 `scrollerInsets` / GPUI Kit 的 inset，让出整个圆角。样子（7 宽、`bg-border`）照 shadcn；显隐 2026-12-16 起照 Base UI 版：超高就显示。

## 面包屑（文档页顶栏 `src/app.rs`，文件夹页 `src/folders.rs`）

| 属性 | shadcn | 我们 | 处理 |
|---|---|---|---|
| 链接 | BreadcrumbLink：`muted-foreground`，hover `foreground` | 同（原来悬停变蓝 `primary_500`） | 改 |
| 当前页 | BreadcrumbPage：`foreground`、常规字重 | `muted-foreground`、常规字重，和前面几段一样，不响应点击 | 有意不同：用户 2026-11-25 要求整条路径同色同字重（「这里不用加黑吧，感觉有点不太统一」）；原来是加粗黑色 |
| 分隔符 | `>` 图标，随列表 `muted-foreground` | 同（原来是图标色，比文字深） | 改 |

## 菜单里的开关行（`MenuItem::switch`）

| 属性 | shadcn / Base UI | 我们 | 处理 |
|---|---|---|---|
| 切换后 | Base UI `Menu.CheckboxItem` `closeOnClick` 默认 false，切换后菜单留着 | 固定留住：点行或开关只切换，Esc、点外面才关 | 一致（用户 2026-11-25 也这样要求：开关切完不关菜单，和页宽选择一致） |
| 开关动画 | Switch 的 thumb `transition-transform`，track `transition-all` | `Switch`：150ms ease-out 滑动，轨道和滑块颜色同步过渡 | 一致 |
| Esc | 关菜单 | 关菜单；编辑器把 Esc 绑成自己的动作，在窗口根部用 `capture_action` 先截住 | 一致（原来编辑器有焦点时 Esc 被拿去选块，菜单关不掉） |
