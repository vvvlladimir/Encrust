### Encrust 界面简体中文翻译，英文原文见 en.ftl。
### 各组注释标明使用这些消息的源文件，详见 docs/design/i18n.md。

## Shared by many panels

common-already-done = 已完成
common-cancel = 取消
common-export = 导出
error-cannot-hand-over = 无法移交 { $name }
error-cannot-open = 无法打开 { $path }
error-cannot-read = 无法读取 { $path }
error-cannot-write = 无法写入 { $path }
profiles-delete = 删除
profiles-edit = 编辑
profiles-every = 所有配置
profiles-shipped = 无法删除此版本内置的配置。
status-exported = 已导出 { $path }
status-opened = 已打开 { $path }
status-saved = 已保存 { $name }
table-profile = 配置
unit-deg = °
unit-g = g
unit-ml = ml
unit-g-ml = g/ml
unit-h = h
unit-m = m
unit-mm = mm
unit-mm2 = mm²
unit-mm3 = mm³
unit-mm-min = mm/min
unit-percent = %
unit-um = µm
unit-px = px
unit-s = s
unit-times = ×
value-deg = { $value }°
value-ml = { $value } ml
value-mm = { $value } mm
value-mm-min = { $value } mm/min
value-mm2 = { $value } mm²
value-s = { $value } s
value-um = { $value } µm

## panels/settings/general.rs

general-language = 语言
general-language-system = 跟随系统（{ $name }）
general-language-untranslated = 界面暂不支持系统语言（{ $tag }），当前以英语显示。
general-start = 启动
general-start-page = 启动时显示起始页
general-start-page-hint = 关闭后，启动时直接显示打印平台。
general-window-size = 记住窗口大小
general-appearance = 主题
general-appearance-system = 跟随系统
general-appearance-light = 浅色
general-appearance-dark = 深色
general-appearance-light-sub = 石板灰与白色
general-appearance-dark-sub = 石墨灰
general-appearance-now-light = 当前为浅色
general-appearance-now-dark = 当前为深色
general-appearance-hint = 选择“跟随系统”后，界面和视口会随桌面主题一起切换。
settings-page-appearance = 外观
settings-group-help = 帮助
settings-find = 搜索设置
settings-words-appearance = 主题 浅色 深色 系统 语言 界面 大小 比例 缩放 放大 缩小 动效 动画
settings-words-general = 窗口大小 起始页 启动 视口 缩放 恢复 自动保存 副本 崩溃 切片文件 文件夹 文件名 模板 配置
settings-words-updates = 更新 发布 版本
updates-this-build = 当前版本为 { $version }
general-viewport = 视口
general-invert-zoom = 向下滚动放大
general-recovery = 恢复
general-autosave = 保留未保存的打印平台副本
general-autosave-hint = 每两分钟保存一次副本，防止 Encrust 意外退出时丢失未保存的平台内容。关闭窗口后会删除副本。
general-motion = 动效
general-scale = 界面大小
# Under the size chosen, when the screen is too small for the window at it.
general-scale-capped = 屏幕无法容纳更大的窗口，当前按 { $percent } 显示。
general-scale-help = 调整文字、面板和按钮的大小，不影响模型大小。在窗口内任意位置按 { $larger } 放大，按 { $smaller } 缩小，按 { $actual } 恢复系统默认大小。
general-reduce-motion = 减少动效
general-sliced-files = 切片文件
general-sliced-dir-system = 保存对话框默认打开此文件夹。清除设置后，将打开系统上次使用的文件夹。
general-sliced-dir-none = 未选择
general-choose-folder = 选择
general-forget-folder = 清除设置
general-file-name = 文件名
general-file-name-reset = 恢复为模型名称
general-file-name-example = 当前将保存为 { $name }
general-file-name-unknown = 以下内容不是占位符，将原样保留：{ $tags }
general-file-name-help = 设置切片文件名。系统会自动添加扩展名，并将文件名中的非法字符替换为下划线。可用占位符：模型 {"{"}model{"}"}、文件类型 {"{"}ext{"}"}、打印机 {"{"}printer{"}"}、树脂 {"{"}resin{"}"}、层厚（µm）{"{"}layer{"}"}、打印平台 {"{"}plate{"}"}、日期 {"{"}date{"}"} 和时间 {"{"}time{"}"}。
general-profiles = 配置
general-profiles-nowhere = 当前系统没有可用于保存配置的位置。
general-profiles-dir = 打印机、树脂和配置均保存在此处。
general-open-folder = 打开文件夹

## panels/inspector/cut.rs

cut-plane = 切割平面
cut-select-model = 请选择要切割的模型。
cut-height = 高度
cut-offset = 偏移量
cut-measured-from-plate = 从打印平台起算。
cut-measured-from-centre = 从模型质心起算。
cut-tilt = 绕 { $axis } 轴倾斜
cut-tilt-note = 平面绕其与轴线的交点旋转。两个倾角均为零时，平面与轴线垂直。
cut-through = 三点确定平面
cut-through-picking = 还需选取 { $left } 个点
cut-afterwards = 切割后
cut-lay-flat = 将两半平放
cut-lay-flat-note = 将两半的切面分别朝下放置。
cut-joints = 连接两半
cut-joints-note = 添加连接件和插孔，方便粘合时对齐两半。
cut-joint-dowels = 定位销
cut-joint-pins = 一体销
cut-joint-magnets = 磁铁
cut-joint-key = 榫槽
cut-joint-dowels-note = 两半都开插孔，销钉放在旁边单独打印，两个切面保持平整，方便添加支撑。
cut-joint-pins-note = 下半部的销钉插入上半部的插孔。
cut-joint-magnets-note = 在两半上分别开孔，用于粘入圆片磁铁。
cut-joint-key-note = 下半部切面周围的凸榫嵌入上半部的凹槽，适用于壁薄、无法容纳销钉的部位。
cut-joint-frustum = 锥形销
cut-joint-rod = 金属杆
cut-joint-dovetail = 燕尾榫
cut-joint-ball = 球头关节
cut-joint-frustum-note = 销钉向顶端逐渐收窄，能让两半自动对齐，打印时也不会形成悬垂。
cut-joint-rod-note = 在两半上分别开孔，插入一段黄铜杆或回形针。对于树脂销钉容易折断的纤细肢体，这种连接最牢固。
cut-joint-dovetail-note = 切面上有一条上宽下窄的导轨。从凹槽开口端沿导轨滑入，即可拼合两半。仅适用于平面切割。
cut-joint-ball-note = 一半的球头卡在另一半的球窝中，使部件可以旋转和倾斜。
cut-profile = 截面形状
cut-profile-note = 沿轴线观察连接件时看到的轮廓。除圆形外，其他形状即使只用一个连接件也能防止两半相对转动。
cut-profile-round = 圆形
# A circle with one side cut flat, like the letter D.
cut-profile-d = D 形
cut-profile-hexagon = 六边形
cut-profile-square = 正方形
cut-profile-triangle = 三角形
cut-rotation = 旋转角度
cut-rod-depth = 每半插入深度
cut-depth = 深度
# How far the sides of a cone lean in.
cut-taper = 锥角
cut-taper-note = 锥形销侧面相对竖直方向向内倾斜的角度。
# How far the sides of a dovetail lean out.
cut-flank = 侧面倾角
cut-direction = 方向
cut-direction-note = 导轨相对切面长边旋转的角度。
cut-swing = 倾角
cut-swing-note = 部件在球头上可倾斜的角度。设为 0 时只能旋转。大于 0 时会斜切掉一部分切面，留出活动空间。
cut-grip = 球窝包覆率
cut-grip-note = 球窝包住的高度占球头总高度的比例。比例越大，卡得越牢，也越难压入。
cut-clearance-note = 间隙指单侧的空隙。关闭树脂公差补偿时，会从间隙中扣除树脂本身的偏移量，使打印后的配合符合设定。
cut-joint-flip = 凸起设在上半部
cut-joint-flip-note = 将原本位于下半部的凸起移到上半部。沿线切割时，切下的部件视为上半部。
cut-place-by-hand = 手动放置
cut-place-by-hand-note = 点击接缝添加连接件，拖动连接件可移动，按住 Alt 点击可移除。红色表示当前位置放不下，该连接件将被忽略。
cut-place-by-hand-note-touch = 轻触接缝添加连接件，拖动连接件可移动。要移除连接件，请开启模型上方的“移除”，再轻触连接件。红色表示当前位置放不下，该连接件将被忽略。
# $lengths is one length, or several apart by a dot, each with its unit.
cut-rod-length = { $count } 段：{ $lengths }
# One line of a list; $why is one of the four below.
cut-spot-refused = 连接件 { $index }：{ $why }
cut-spot-off-face = 超出切面范围
cut-spot-at-edge = 离边缘太近
cut-spot-crowded = 离其他连接件太近
cut-spot-another-ball = 这块切面上已有球头关节
cut-spot-shallow = 此处深度不足
cut-spot-taken = 与切割线 { $cut } 的连接结构冲突
cut-per-piece = 每块数量
cut-auto-size = 按切面确定尺寸
cut-auto-size-note = 根据每块切面的可用空间，选用尽可能粗的销钉。
# A reading: the size the pegs came out at when sized from the cut face.
cut-auto-built = 实际尺寸
# The widest peg's diameter by its length.
cut-auto-built-size = { $diameter } × { $length } mm
cut-diameter = 直径
cut-length = 长度
cut-thickness = 厚度
cut-width = 宽度
cut-clearance = 间隙
cut-keyed = 缩细一根销钉
cut-keyed-note = 让一根销钉比其他销钉细，使两半只能按一个方向拼合。
cut-cutting = 正在切割模型
cut-cancelled = 已取消切割
cut-parts = 部件
cut-parts-mark = 标记部件
cut-parts-click = 在模型上选取部件
cut-parts-unmark = 清除标记
cut-parts-mark-note = 标记部件后，点击“拆分”即可在部件与模型其余部分相连的狭窄处平切，其他表面保持不变。
cut-parts-smallest = 部件最小尺寸
cut-parts-smallest-note = 小于此尺寸的碎块会并入与其接触的部件。若未接触任何部件，则会被丢弃。
cut-fit-none = 此处放不下连接结构
cut-fit-none-why = 切割模型时将跳过此连接。
cut-fit-try-key = 可尝试使用榫槽，此处可能放得下。
cut-fit-unjoined = 两半无法在此处连接
cut-fit-changed = 实际连接结构将与设置不同
cut-fit-fewer-why = 没有空间放置其余连接件。

# Tooltips of the button beside a size at which fewer fixings fit than asked.
cut-fit-take = 设为可容纳的最大值 { $value }
cut-fit-take-all = 将两项尺寸都设为可容纳的最大值
cut-without-joint = 切割模型时将不添加连接结构。撤销可恢复原模型。
cut-replaces = 原模型将替换为两个模型。撤销可恢复原模型。
cut-cut = 切割
cut-split = 拆分
# The Cut tool's button in the Parts mode, cutting the model into all its parts at once.
cut-parts-cut-all = 切成 { $count } 个部件
cut-parts-unpainted = 仍在为模型涂色划分部件。
cut-parts-no-cuts = 没有相邻的部件，无需切割。
cut-parts-settling = 仍在更新切割线。
cut-parts-paint = 涂色划分部件

## cut.rs

cut-nothing-selected = 未选择要切割的对象
cut-misses = 平面与 { $name } 不相交，无法切割
cut-through-in-line = 三点共线，无法确定平面，请重新点击选取
cut-undrilled = 无法在 { $name } 上精确开孔，切割后两半都会丢失这些孔
cut-parts-paint-cancelled = 已取消涂色
cut-lower-name = { $name }（下半部）
cut-upper-name = { $name }（上半部）
cut-part-name = { $name }（部件 { $index }）
cut-dowel-name = { $name }（定位销 { $index }）
cut-no-room-for-joint = 切面上没有空间添加连接结构。
# A verdict under the joint's sizes, before the cut is made and in the notice after it.
cut-fit-some = 要放置的 { $asked } 个连接件中只能放下 { $placed } 个。
# A changed size, by the name of its row: "Height: 1.50 mm instead of 2.00 mm".
cut-fit-smaller = { $size }：由 { $asked } 缩小为 { $built }
cut-fit-thin-wall = 连接处周围的壁厚仅剩 { $wall }。
cut-fit-most = { $size }：最大可设为 { $value }
cut-fit-most-together = { $size }：同时缩小另一项尺寸时，最大可设为 { $value }
cut-fit-not-relief = 无法沿单一方向拉开两半
cut-fit-not-flat = 燕尾榫需要平整的切面
cut-fit-blocked = 模型本身形成阻挡，无法沿连接方向将两半推合
cut-fit-no-tip = 锥形销顶端会变成尖点，按当前角度和直径，高度最多为 { $most }
cut-fit-no-grip = 球窝无法卡住球头，按当前间隙，球窝至少要包住球头高度的 { $least }%
cut-joint-failed = 无法在两半上生成连接结构，已保留原切面：{ $reason }
# Each starts with a space: it follows the cut's position directly.
cut-with-pins = 下半部有 { $count } 根一体销。
cut-with-dowels = 两半均已开好插孔，{ $count } 根定位销在旁边单独打印。
cut-with-magnets = 每半均有 { $count } 个磁铁孔。
cut-with-key = 已沿 { $count } 块切面的边缘设置榫槽。
cut-with-cones = 两半由 { $count } 根锥形销连接。
cut-with-rods = 两半均已为 { $count } 根金属杆开孔。
cut-with-dovetail = 已在 { $count } 块切面上设置燕尾榫连接。
cut-with-balls = 两半由 { $count } 个球头关节连接。
cut-bare = 有 { $count } 块切面放不下连接件。
cut-done = 已在 { $axis } 轴 { $position } mm 处切割 { $name }
cut-done-tilted = 已横切 { $name }，切面相对 { $axis } 轴的垂直面倾斜 { $degrees }°
cut-done-open = 已切割 { $name }，有 { $open } 条切割轮廓未闭合，未封口
cut-nothing-to-split = 未选择要拆分的对象
cut-line-unfinished = 请先在模型上画线。两点即可连线，闭合至少需要三点。
cut-line-misses = { $name } 完全位于线的一侧，无法切割
cut-line-not-solid = 沿线切割需要封闭实体，请先修复未封闭的 { $name }
cut-line-done = 已沿线切割 { $name }
cut-line-too-few = 切割线至少需要 { $count } 个互不重合的点
cut-line-crosses = 切割线自相交，请调整点的位置
cut-line-flat = 闭合线未围出可切割的区域
cut-line-no-direction = 无法确定画线时的视图方向
cut-one-piece = { $name } 是一个整体
cut-split-done = 已将 { $name } 拆分为 { $count } 个部件
cut-cleaned = 已清理 { $name }，模型为一个整体
cut-split-joined = 已将 { $count } 个碎块并入与其接触的部件。
cut-split-dropped = 已丢弃 { $count } 个孤立碎块。
cut-split-failed = 无法拆分模型：{ $reason }
cut-parted-off = 已从连接处切下 { $name } 上标记的部件
cut-no-neck = 从标记点出发未找到可切割的狭窄连接处
cut-mended = 已修复 { $count } 个部件，使其封闭。
cut-parts-done = 已将 { $name } 切成 { $count } 个部件
cut-parts-one = 未能从 { $name } 切下任何部件，模型保持完整
cut-parts-failed-which = 切割线 { $cuts }（共 { $count } 条）未能切下部件，相关部件仍连在一起。
cut-parts-unjoined = 有 { $count } 处切口未添加连接结构。
cut-parts-short = 有 { $count } 处切口的连接件数量少于设定值或尺寸小于设定值。

## panels/inspector/cut.rs

cut-keep-both = 全部保留
cut-keep-lower = 下半部
cut-keep-upper = 上半部
# The two sides of a cut along a line: the side the line cuts off, and the model left.
cut-keep-part = 切下的部件
cut-keep-rest = 剩余部分
cut-mode-plane = 平面
cut-mode-line = 线
cut-mode-parts = 部件
cut-line = 切割线

## panels/inspector/cut/line.rs

cut-line-empty = 在模型上按下以放置第一个点。
cut-line-points = 点数
cut-line-shape = 形状
cut-line-open = 开放
cut-line-closed = 闭合
cut-line-knife-note = 开放线会沿画线时的视图方向直接切穿模型。将线闭合即可沿轮廓切下部件。
cut-line-take-back = 移除最后一个点
cut-line-clear = 清除切割线
cut-snap-corner = 角点
cut-snap-edge = 棱边
cut-snap-free = 自由
cut-snap-note = 将点吸附到表面转折处最近的角点或棱边，或精确放在指定位置。
# A closed line either cuts across a surface spanned over it, or straight through the model.
cut-line-film = 沿面切割
cut-line-through = 贯穿切割
cut-line-film-note = 沿闭合线张成的曲面切割，只切下闭合线围住的部分。
cut-line-through-note = 沿画线时的视图方向，将闭合轮廓贯穿整个模型。

## panels/inspector/cut/parts.rs

# The three steps of the Parts mode: painting the parts, going over the cuts between them, joining them.
cut-parts-step-parts = 部件
cut-parts-step-cuts = 切割线
cut-parts-step-joints = 连接
cut-parts-reading = 正在为模型涂色划分部件…
cut-parts-precision = 精度
# The three counts of parts the model's own shape offers, fewest first.
cut-parts-precision-low = 低
cut-parts-precision-middle = 中
cut-parts-precision-high = 高
cut-parts-precision-note = 根据模型形状提供三档划分精度。精度低时部件少而大，精度高时部件多而小。更改精度会撤销合并和手动涂色操作。
cut-parts-count = 部件数
cut-parts-part = 部件 { $index }
cut-parts-size = { $x } × { $y } × { $z } mm
cut-parts-too-big = 有 { $count } 个部件超出打印机的成型范围
cut-parts-too-big-which = 部件 { $parts }（共 { $count } 个）
cut-parts-merge = 合并所选部件
cut-parts-brush = 手动涂色
cut-parts-brush-note = 每一笔都会将涂过的区域划给列表中选中的部件，未选中时则划给起笔处的部件。按住 Alt 涂色可将该部件的面划给相邻部件。
cut-parts-brush-note-touch = 每一笔都会将涂过的区域划给列表中选中的部件，未选中时则划给起笔处的部件。开启模型上方的“让出”后，涂色可将该部件的面划给相邻部件。
cut-parts-plain = 其他拆分方式
cut-parts-finding = 正在查找切割线…
cut-parts-cuts = 切割线
cut-parts-cut = 切割线 { $index }
# Which two parts a cut runs between, as part numbers.
cut-parts-between = { $part } · { $other }
# A cut the user drew on the model, not one found between two parts.
cut-parts-drawn = 手绘
cut-parts-remove-cut = 移除切割线并合并两侧部件
cut-parts-draw = 绘制切割线
cut-parts-cuts-note = 每条切割线都沿两个部件的交界处环绕一周。点击切割线可定位到该处，再沿模型表面拖动线上的点。手绘切割线会切下其围住的部分。
cut-parts-joints = 连接
cut-parts-joints-all = 所有切割线
cut-parts-joints-chosen = 所选切割线
cut-parts-joints-note = 所有切割线默认使用统一的连接设置，也可为所选切割线单独设置。
cut-parts-joints-reading = 正在查找连接位置…
cut-parts-joints-joined = 已添加连接的切割线
# The value beside "Cuts joined".
cut-parts-joints-joined-of = { $joined } / { $cuts }
cut-parts-joints-plain = 有 { $count } 条切割线未添加连接
# Clicked, the notice selects the next such cut, brings the camera round to it and shows why.
cut-parts-joints-plain-go = 点击跳转到下一条未添加连接的切割线并查看原因。

## workspace.rs

tool-select = 选择
tool-measure = 测量
tool-repair = 修复
tool-hollow = 抽壳
tool-drain = 排液
tool-cut = 切割
tool-relief = 浮雕
tool-supports = 支撑
tool-paint = 涂绘
tool-shape = 形状
tool-check = 检查
tool-print-settings = 打印设置

## shortcuts.rs

action-undo = 撤销
action-redo = 重做
action-select-all = 全选
action-deselect = 取消选择
action-duplicate = 创建副本
action-remove = 从打印平台移除
action-toggle-shown = 隐藏或显示所选模型
action-show-all = 显示平台上的所有模型
action-close-line = 闭合线条
action-next-view = 下一个视图
action-previous-view = 上一个视图
action-frame-view = 适配视图
# Draws every plate of the project in a row beside the one being edited, or only that one.
action-all-plates = 并排显示所有平台
action-interface-larger = 放大界面
action-interface-smaller = 缩小界面
action-interface-actual = 界面缩放跟随系统
action-settings = 设置
action-sheet = 快捷键列表
action-find = 查找
action-layer-on = 前进一层
action-layer-back = 后退一层
action-ten-layers-on = 前进十层
action-ten-layers-back = 后退十层
action-play = 播放
action-new-plate = 新建打印平台
action-new-project = 新建项目
action-open-project = 打开项目
action-save-project = 保存项目
action-save-project-as = 项目另存为
action-import-model = 导入模型
action-slice = 切片
shortcut-group-tools = 工具
shortcut-group-plate = 打印平台
shortcut-group-window = 窗口
shortcut-group-layers = 切片层
shortcut-group-files = 文件
shortcut-group-view = 视图
shortcut-group-pointer = 鼠标和触控板
gesture-move-focus = 在控件间切换焦点
gesture-move-focus-keys = Tab、Shift Tab
gesture-press-focus = 按下当前焦点所在的控件
gesture-press-focus-keys = Enter 或 Space
gesture-leave-focus = 让焦点离开当前控件
gesture-leave-focus-keys = Esc
gesture-add-selection = 添加到选区
gesture-add-selection-keys = 按住 Cmd 点击
gesture-pick-between = 选中列表中两项之间的所有项
gesture-pick-between-keys = 按住 Shift 点击
gesture-orbit = 旋转视图
gesture-orbit-keys = 拖动
gesture-pan = 平移
gesture-pan-keys = 按住右键拖动
gesture-zoom = 缩放
gesture-zoom-keys = 滚动
gesture-zoom-mask = 放大掩膜
gesture-zoom-mask-keys = 滚动或双指缩放
gesture-move-mask = 移动掩膜
gesture-move-mask-keys = 拖动
gesture-whole-mask = 显示完整掩膜
gesture-whole-mask-keys = 双击
status-removed-models = 已移除 { $count } 个模型

## panels/shortcuts_sheet.rs

shortcuts-title = 键盘快捷键
shortcuts-find = 查找快捷键
shortcuts-all = 所有快捷键
shortcuts-list-keyboard = 键盘
shortcuts-list-pointer = 指针
shortcuts-changed = 已更改 { $count } 项
shortcuts-none-found = 找不到该名称的快捷键
shortcuts-taken = { $keys } 已用于“{ $action }”
shortcuts-taken-why = 替换后，“{ $action }”将不再使用此快捷键，其他快捷键保持不变。
shortcuts-replace = 替换
shortcuts-keep = 取消
shortcuts-reset-all = 重置所有快捷键
shortcuts-reset-all-asked = 要重置所有快捷键吗？
shortcuts-reset-all-tooltip = 将所有操作的快捷键恢复为默认值
shortcuts-stop = 停止录入并放弃更改

## ui/widgets/binding.rs

binding-change = 点击录入其他快捷键
binding-listening = 请按下快捷键
binding-done = 完成
binding-stop = 停止录入并放弃更改
binding-add = 添加快捷键
binding-clear = 移除此快捷键
binding-reset = 恢复默认快捷键

## settings.rs

settings-page-supports = 支撑
settings-page-hollow = 抽壳
settings-page-drain = 排液
settings-page-recipes = 方案
settings-page-general = 常规
settings-page-updates = 更新
settings-tab-resins = 树脂
settings-tab-machine = 打印机
settings-tab-network = 网络
settings-new-resin = 新建树脂
settings-new-printer = 新建打印机
settings-new-profile = 新建配置
settings-new-recipe = 新建方案
settings-copy-name = { $name } 副本

## supports.rs

supports-placing-place = 放置
supports-placing-fill = 填充
supports-placing-block = 禁放
supports-placing-erase = 擦除
supports-nothing-visible = 打印平台上没有可见的模型可供支撑。
supports-pick-a-model = 选择模型以生成支撑。按住 Cmd 点击可加选其他模型。
supports-pick-a-model-touch = 选择模型以生成支撑。
# Beside the cursor while a carried support is refused: what stops it standing there.
supports-refused-collides = 与模型碰撞
supports-refused-leans = 倾斜角度过大
supports-refused-no-footing = 底脚无处落脚
supports-refused-no-hold = 支撑头没有可接触的表面
supports-refused-too-long = 小支柱长度过长
supports-nothing-visible-error = 打印平台上没有可见的模型可供支撑
supports-placed =
    { $count ->
        [0] 打印平台上没有需要支撑的地方
       *[other] 已放置 { $count } 个支撑
    }
supports-cancelled = 已取消放置
supports-placed-sized = 已放置 { $count } 个支撑：轻型 { $light } 个、中型 { $medium } 个、重型 { $heavy } 个、稳固支撑 { $steady } 个
supports-auto-no-shape = { $name } 使用的支撑配置 { $id } 不在配置库中
supports-no-automatic = 配置库中没有自动支撑配置
supports-no-profile = 配置库中没有支撑配置 { $id }
supports-group-name = 第 { $index } 组
supports-cannot-grow = 无法生成支撑：{ $reason }
supports-growth-stopped = 支撑生成已停止，未返回结果
surfaces-cannot-build = 无法准备支撑的落脚面：{ $reason }
surfaces-build-stopped = 支撑落脚面的准备工作已停止，未返回结果

## panels/title_bar/agents.rs

# The agents' ring, as a screen reader names it.
agents-title = 智能体
# A group of the list, one an agent: its chat client's name, then what it does now.
agents-working = { $client } · 工作中
agents-idle = { $client } · 等待中
# A second agent of the same chat client, numbered.
agents-numbered = { $client } { $number }
# The name of an agent whose chat client gave none.
agents-unnamed = 智能体
# Under an agent while it opens a model as a new job, before the job has a revision.
agents-opening = 正在打开模型…
# Under a model's name in the list: its latest revision and what the check found in it.
agents-revision-clean = 修订版 { $revision } · 未发现问题
agents-revision-problems = 修订版 { $revision } · 发现问题
agents-revision = 修订版 { $revision }
agents-revision-project = 修订版 { $revision } · 项目
# Under a model's name while its agent works on it: what the agent does now.
agents-starting = 修订版 { $revision } · 正在启动
agents-checking = 修订版 { $revision } · 正在检查
agents-drawing = 修订版 { $revision } · 正在生成图片
agents-writing = 修订版 { $revision } · 正在写入文件
agents-sending = 修订版 { $revision } · 正在发送到打印机
agents-reading-print = 修订版 { $revision } · 正在查看打印结果
agents-changing = 修订版 { $revision } · 正在修改模型
agents-show-tooltip = 在打印平台上显示此修订版
agents-open-project-tooltip = 打开此项目
agents-hide-tooltip = 从列表中隐藏，直到智能体接手下一个模型
agents-delete-tooltip = 从磁盘删除此任务及其所有修订版
# The delete button while the agent runs a tool on this job.
agents-delete-busy-tooltip = 智能体正在处理此任务
# The agents' ring on hover, a line an agent at work: its group name, the model, what it does, and for how long.
agents-ring-line = { $agent }：{ $model }，{ $detail }，{ $time }
# The same while the agent works on no model yet.
agents-ring-busy = { $agent }，{ $time }
# A row under the agents when one's chat client extension is of another version than this window.
agents-extension-update = 更新聊天客户端扩展
agents-extension-version = 扩展 { $extension } · 窗口 { $window }
agents-extension-update-tooltip = 下载并打开与当前窗口版本匹配的扩展
agents-follow = 跟随智能体
agents-follow-tooltip = 智能体每次保存修订版后，立即在打印平台上应用该版本

## link.rs

# A chat client prepares a model over MCP; each change it keeps is a numbered revision of its job, shown again on the plate.
link-replaying = 正在显示聊天客户端任务 { $job } 的修订版 { $revision }
# The name of the plate an agent's job stands on, when the model's name is a plate's already.
link-plate-numbered = { $model } { $number }
# A revision the user asked to see from the agents' list that was made by edits on the plate shown, so it is there already.
link-revision-on-plate = 任务 { $job } 的修订版 { $revision } 在此平台上创建，已显示在这里
link-revision-unreadable = 无法读取任务 { $job } 的修订版 { $revision }
# The agents' list named a job whose folder name is not a job's.
link-no-job = 没有名为 { $job } 的任务
# The system stopped the window from reading a revision's plate off the drawing thread.
link-plate-unread = 无法读取此修订版的打印平台

## measure.rs

measure-snapped-corner = 已吸附到角点
measure-snapped-edge = 已吸附到棱边
measure-snapped-free = 自由

## panels/inspector/supports.rs

supports-grow-inside = 生成空腔支撑
supports-grow-inside-tooltip = 移除抽壳模型空腔内的支撑，再按上方配置重新生成。“生成支撑”只在模型外部生成支撑。
supports-remove-inside = 删除空腔支撑
supports-remove-inside-tooltip = 移除抽壳模型空腔内的 { $count } 个支撑，包括手动编辑过的支撑。
supports-removed-inside = 已从空腔中移除 { $count } 个支撑
supports-where = 位置
supports-clean-surface-about = 涂绘外观面。自动生成支撑时，这些区域的接触点间距会加大，并使用最细的支撑头。
supports-picked = 已选中
supports-picked-help = 点击“重新生成”可将所选支撑交回自动处理，下次生成时将重新构建这些支撑。点击“移入当前组”可按当前组的配置重建所选支撑。点击“合并为一个”可将同一模型上的支撑合并为共用一根主干的树状支撑。
supports-stat-parts = 部件
supports-stat-supports = 支撑
supports-move-to-group = 移入当前组
supports-grow-these-again = 重新生成
supports-merge-these = 合并为一个
supports-merge-refused-collides = 无法合并这些支撑：合并后会与模型碰撞。
supports-merge-refused-leans = 无法合并这些支撑：合并后支杆倾斜角度过大。
supports-merge-refused-no-footing = 无法合并这些支撑：主干无处落脚。
supports-merge-refused-no-hold = 无法合并这些支撑：有支撑头找不到可接触的表面。
supports-merge-refused-too-long = 无法合并这些支撑：合并后小支柱会过长。
supports-remove-these = 移除这些支撑
supports-grow-again = 重新生成支撑
supports-grow = 生成支撑
supports-grow-tooltip = 对 { $scope } 进行切片，找出下方没有支撑的区域。
supports-placing = 放置支撑
supports-sizes = 尺寸
support-sizes-help = 支撑承重越大，尺寸就越大。对于孤岛或悬垂区域，将支撑头上方的模型体积平均分给该支撑及其上方的所有支撑，即可得到每个支撑的分摊体积。台阶按单层向外伸出的树脂量确定尺寸。各数值表示采用相应支撑形状的最低阈值。
support-islands-help = 小孤岛下方的支撑头间距小于设定的接触点间距。孤岛面积达到下方第一个阈值时间距加大，达到第二个阈值时使用设定的完整间距。
support-island-wider = 加大间距的最小孤岛面积
support-island-full = 使用完整间距的最小孤岛面积
supports-place = 放置
support-size-share = { $shape } 的分摊体积
support-size-step = { $shape } 的台阶体积
support-group-steps = 台阶
support-group-steadying = 稳固支撑
support-steps-help = 台阶是单层内向外伸出的平台，大小取决于伸出部分的树脂量。从台阶边缘向上延伸的面，如果相对垂直方向的倾角超过“台阶附近倾角”，则在指定高度范围内与台阶一起支撑。
support-step-height = { $shape } 的支撑高度范围
support-step-lean = 台阶附近倾角
support-steadying-help = 如果部件沿斜面向上延伸且不会下垂，可用少量细支撑加以稳固，防止离型时晃动。倾角指定斜面偏离垂直方向多少度时开始添加稳固支撑，间距指定支撑之间的距离，最小斜面面积指定需要稳固的斜面至少要有多大。
support-steady-lean = 倾角
support-steady-spacing = 间距
support-steady-area = 最小斜面面积
supports-remove-picked-tooltip = 移除所选模型的支撑
supports-on-picked = 所选模型上
supports-profiles = 配置
supports-edit-profiles = 编辑配置
supports-mode-pick = 选择支撑
supports-mode-place = 放置支撑
supports-mode-area = 涂绘支撑区或禁放区
supports-mode-shape = 支撑形状
supports-lost-head-blocked = 有 { $count } 个支撑没有足够空间容纳支撑头
supports-lost-faces-up = 有 { $count } 个支撑位于朝上的面上
supports-lost-no-ground = 有 { $count } 个支撑无处落脚
supports-under-clearance = 有 { $count } 个支撑与模型的距离小于设定间隙
supports-drop-preset = 移除 { $name } 及其 { $count } 个支撑
supports-clear-preset = 移除其 { $count } 个支撑
bin-click-again = 再次点击即可移除

## panels/settings.rs

settings-title = 设置
settings-group-profiles = 工具配置
settings-group-window = 应用程序
settings-shortcuts = 键盘快捷键
settings-import = 导入
settings-cannot-export = 无法导出配置
settings-cannot-delete = 无法删除配置
settings-cannot-reset = 无法重置读取失败的配置
settings-name = 名称

## panels/settings/machines.rs

machines-title = 打印机和树脂
machines-search = 我的打印机
machines-no-match = 找不到该名称的打印机。
machines-from-library = 从打印机库中选择
machines-add = 添加打印机
machines-from-file = 选择打印机配置文件，或将文件拖放到此处
machines-import = 导入打印机
machines-remove = 移除此打印机
machines-import-file = 从文件导入打印机
machines-pick = 选择打印机，或从打印机库中添加一台。
machines-in-hand = 当前平台使用的打印机
machines-maker-format = { $maker } · .{ $format }
machines-use = 使用此打印机
machines-cannot-add-printer = 无法添加打印机
machines-cannot-add-machine = 无法添加此打印机
machines-cannot-add-a-resin = 无法添加树脂
machines-cannot-add-resin = 无法添加此树脂
machines-cannot-duplicate-resin = 无法复制此树脂
machines-cannot-remove = 无法移除此打印机
machines-cannot-take-resin-off = 无法移除此树脂
machines-cannot-delete-resin = 无法删除此树脂

## panels/inspector/check.rs

check-filter-islands = 孤岛
check-support-islands = 为孤岛添加支撑
check-previous = 上一个问题
check-next = 下一个问题
check-stood =
    { $count ->
        [0] 所有孤岛下方都没有可添加支撑的底面
       *[other] 已在 { $group } 中添加 { $count } 个支撑
    }
check-fact-checking = 正在检查
check-fact-none = 无问题
check-fact-issues = { $count } 个问题
check-reading = 正在逐层读取切片…
# Shown under the issues a quick background check found, while the full check runs.
check-quick-found = 以上为快速检查结果。正在逐像素读取…
check-reads-layers = 检查时需要读取切片层。打印平台上有模型且已选定打印机后，软件就会自动切片。
check-measuring = 正在测量
check-hardest-pull = 最大离型力
check-disc = 等效圆盘直径
check-widest-step = 最大层间面积增幅
check-grows-by = 面积增加
check-layer = 第 { $layer } 层
check-layer-lower = 第 { $layer } 层
check-peel = 离型
check-nothing-found = 未发现可能导致打印失败的问题
check-nothing-found-why = 未发现孤岛，所有细颈的受力均在承受范围内，各层的离型力也均未超限。
check-issues-help = 孤岛从半空开始打印，会粘在离型膜上。脆弱的细颈可能被侧向拉力拉断，封闭的空腔会在抬升时产生吸盘效应，过薄的部位可能无法成型。点击某一行可跳转到对应层。
check-peel-help = 每次抬升都会将新固化的一层从离型膜上分离。层面积越大，离型力越大。最大离型力对应受力最大的一层，以产生相同离型力的圆盘大小表示。最大层间面积增幅对应面积比上一层增加最多的位置。倾斜模型或抽壳可降低这两项数值。
check-put-islands-back = 恢复孤岛
check-remove-islands = 移除孤岛
check-remove-islands-note = 从输出文件中擦除孤岛并重新检查。只移除孤岛，保留其上方的部分，并将这些部分列入待添加支撑的清单。
check-hanging-passes = 另移除孤岛上方的 { $count } 层。
check-remove-next = 移除接下来的 { $count } 个孤岛
check-remove-next-note = 从每个仍悬空的部件上再移除一层，即其起始层，然后重新检查。
check-no-islands-to-take = 没有可移除的孤岛
check-erased-note = 已从文件中擦除。下方列出了仍悬空的部分。
check-more-layers = 另有 { $count } 层
check-section-cups = 吸盘
check-section-levers = 脆弱细颈
check-drill-cups = 为吸盘打孔
check-support-levers = 为细颈添加支撑
check-auto-orient = 自动调整朝向
check-least-peel = 减小离型力
check-lift-settings = 抬升设置
check-place = 移至空闲位置
check-fit-volume = 缩放至适合打印尺寸
check-combine = 组合
check-drill-drains = 开排液孔
check-cups-vent-help = “为吸盘打孔”会在每个吸盘底部最薄的壁上开一个排气孔，让空气进入以消除吸力。若吸盘紧贴打印平台或壁太厚，请手动用支撑垫高模型或转动模型。“自动调整朝向”会寻找不会形成吸盘的朝向。
check-necks-held-help = “为细颈添加支撑”会在每个脆弱细颈承载的部件下方添加足够的支撑，使细颈能够承受载荷。“自动调整朝向”会寻找能减轻细颈负荷的朝向。
check-stood-levers =
    { $count ->
        [0] 所有脆弱细颈承载的部件都没有可添加支撑的底面
       *[other] 已在 { $group } 中添加 { $count } 个支撑
    }
check-vented-cups =
    { $count ->
        [0] 所有吸盘的壁都太厚，无法打孔
       *[other] 已为吸盘开设 { $count } 个排气孔
    }
check-cups-on-the-plate = 有 { $count } 个吸盘紧贴打印平台，请用支撑垫高模型或转动模型
# Set after a fix's result: how many issues it could not fix.
check-left-to-you = 还有 { $count } 处需要手动修复
# A section of Check's panel: what reading the layers of the stack found.
check-layers = 切片层检查
# A card of Check: models past the plate, in its inset, or meeting another.
check-card-way = 摆放位置
# A card of Check: models that hold resin they should not.
check-card-resin = 抽壳与排液
# A card of Check: models whose supports were made while their plate printed another resin.
check-card-other-resin = 为其他树脂生成的支撑
check-card-thin = 过薄部位
# Beside a kind of issue that has no automatic fix.
check-card-by-hand = 手动处理
# Beside a kind of issue found on several layers.
check-card-layers = 第 { $first }–{ $last } 层
check-thin-no-fix = 无法自动修复，请在模型中加厚这些部位。
check-fact-fixing = 正在修复
check-undo-fix = 撤销本次修复
check-fix-all = 全部修复
check-fix-issues-tip = 先移开位置不当的模型，再开排液孔和吸盘排气孔，最后添加支撑。一次撤销即可还原所有更改。
check-place-tip = 只将位置不当的模型移到最近的空闲位置，必要时旋转模型使其放得下。若没有足够空间，则重新排列整个平台上的模型。
check-fit-volume-tip = 缩小超出成型范围的模型，直至能放入成型范围内。
check-combine-tip = 在“浮雕”中打开两个相接的模型，以便将它们组合为一个。
check-drill-drains-tip = 为每个封闭模型寻找能排空树脂的排液孔位置。
check-support-islands-tip = 在每个孤岛下方添加一个支撑，并将这些支撑单独分组。
check-put-islands-back-tip = 将已移除的孤岛恢复到文件中。
check-least-peel-tip = 将模型转到离型膜所受离型力最小的朝向。
check-lift-settings-tip = 打开抬升设置。
check-plate = 打印平台检查
check-plate-help = 模型停止移动后即可发现这些问题，无需读取切片层。点击某一行可定位到相应问题。
# Beside a model's name, where it, its supports or its raft stand.
check-row-past = 超出成型范围
# Beside a model's name, where it, its supports or its raft stand.
check-row-inset = 位于平台边缘预留区
# The other model's name.
check-row-meets = 与 { $name } 相接
# Beside the name of a hollowed model none of whose holes drains its cavity.
check-row-sealed = 已抽壳但无有效排液孔
# Beside the name of a solid model that hollowing would save much resin on.
check-row-solid = 建议抽壳
# Beside a model's name: its supports were made while it stood on a plate printing this resin.
check-row-other-resin = 支撑按 { $resin } 生成
check-row-hanging = 下方悬空 · { $area } mm²
check-row-islands =
    { $count ->
        [1] { $area } mm²
       *[other] { $count } 个孤岛 · { $area } mm²
    }
check-row-lever = { $lever } mm · { $stress } MPa
check-row-levers = { $count } 处脆弱细颈 · { $stress } MPa
check-row-cup = { $area } mm²
check-row-cups = { $count } 个吸盘 · { $area } mm²
check-row-thin =
    { $count ->
        [1] { $width } mm
       *[other] { $count } 处过薄 · { $width } mm
    }
check-row-peel = { $force } N
check-issue-island = 孤岛
check-issue-hanging = 移除后悬空的部件
check-issue-lever = 脆弱细颈
check-issue-peel = 离型力过大
check-issue-cup = 吸盘
check-issue-thin = 过薄部位
check-removed = 已从文件中移除 { $count } 个孤岛

## panels/prepare_row.rs

prepare-row-tooltip = 为 { $scope } 做打印准备。
prepare-row-recipe = 打印准备所用的方案
# Over the held run square while a run waits; Continue and End are in its notice.
prepare-row-waiting = 打印准备正在等待，请在通知中选择继续或结束。
# Group names in the list of recipes.
prepare-row-built-in = 内置方案
prepare-row-yours = 我的方案
prepare-row-edit-recipes = 编辑方案

## panels/plate_summary.rs

summary-layer = 层
summary-layer-range = { $fewest } 至 { $most }
summary-layers = 层
summary-vertices = 顶点数
summary-triangles = 三角面数
summary-price = 价格
summary-exposure = 曝光
summary-cured-area = 固化面积
summary-volume = 体积
summary-weight = 重量
summary-time = 时间
summary-resin = 树脂
summary-time-to-layer = 打印至此用时
summary-details = 详情
summary-model = 模型
summary-supports = 支撑
summary-broken = 有 { $count } 个模型损坏
summary-broken-why = 这 { $count } 个模型切片后可能无法打印。

## ui/widgets.rs

duration-hours = { $hours }h{ $minutes }m{ $seconds }s
duration-minutes = { $minutes }m{ $seconds }s
ago-never = 从未
ago-just-now = 刚刚
ago-minutes = { $count } 分钟前
ago-hours = { $count } 小时前
ago-days =
    { $count ->
        [1] 昨天
       *[other] { $count } 天前
    }
ago-weeks =
    { $count ->
        [1] 上周
       *[other] { $count } 周前
    }

## ui/widgets/field.rs

field-back-to = 恢复为 { $value } { $unit }
field-printer-address = 打印机地址

## ui/widgets/field/condition.rs

# The button beside a condition box that lists the names it can read.
condition-insert = 插入值

## ui/widgets/layout.rs

dialog-close = 关闭  Esc
# The same tooltip where there is no Esc key.
dialog-close-touch = 关闭
# Tooltip of the arrow in the title row of the Settings, Machine and resin and Keyboard shortcuts windows on a phone: one step back, out of an open form or brand, or to the window's list.
dialog-back = 返回

## ui/widgets/list.rs

list-hide = 在视图中隐藏
list-show = 在视图中显示

## ui/widgets/colour.rs

# Hover text of a colour swatch: what it colours, then its hex code.
colour-swatch = { $name } { $hex }
colour-opacity = 不透明度 { $percent }%

## ui/widgets/touch_bar.rs

# One line of the list behind the touch bar's question mark. $gesture is `hint-tap` or `hint-drag`,
# $what one of the `hint-*` texts, a thing or a verb: "Tap: two points", "Drag: erase".
touch-gesture = { $gesture }：{ $what }

## panels/inspector/measure.rs

measure-reading = 测量结果
measure-caught = 已捕捉
measure-clear = 清除
measure-points = 点
measure-planes = 平面
measure-snap-to = 吸附到
measure-snap-corner = 角点
measure-snap-edge = 棱边
measure-snap-free = 自由选点
measure-snap-corner-note = 测量点会吸附到表面转折处最近的角点。
measure-snap-edge-note = 测量点会吸附到表面转折处最近的棱边。
measure-snap-free-note = 测量点会停留在指定位置。
measure-show-axes = 在视图中显示 dX、dY、dZ
measure-along-surface = 沿表面测量
# A reading's label: the length of the shortest way between the points over the model.
measure-on-surface = 沿表面距离
measure-walk-finding = 正在查找沿表面的最短路径…
measure-walk-apart = 两点不在同一个模型上，没有相连的表面。
measure-walk-unreachable = 两点位于模型的不同壳体上，没有相连的表面。
measure-walk-stopped = 已取消查找，尚未找到沿表面的路径。
measure-walk-failed = 未找到沿表面的路径：{ $why }。
measure-second-point = 请选择第二个点。
measure-two-points = 请在模型上选择两个点。
measure-distance = 距离
measure-second-face = 请选择第二个平面。
measure-two-faces = 请在模型上选择两个平面。
measure-gap = 间距
measure-angle = 夹角
measure-between-centres = 中心距
measure-not-parallel = 两平面不平行，间距不固定。

## panels/inspector/hollow.rs

hollow-shell = 壳体
hollow-infill = 填充
hollow-keep-solid = 保持实心
hollow-keep-thin = 薄处保持实心
hollow-keep-thin-note = 模型厚度低于此值的部位会保持实心，避免手指、刀刃等较薄部位被抽壳。
hollow-thinner-than = 厚度小于
hollow-keep-solid-clicks = 点击模型可让该处保持实心，按住 Shift 点击可从上一个实心区延伸一根实心杆，按住 Alt 点击实心区可将其移除。
hollow-keep-solid-clicks-touch = 轻触模型可让该处保持实心。开启模型上方的“实心杆”后，轻触即可从上一个实心区延伸一根实心杆。开启“移除”后，轻触实心区即可将其移除。
hollow-drainage = 排液
hollow-looking = 正在查找残留树脂
hollow-drains = 打印平台上所有空腔内的树脂均可排出。
hollow-trapped = 有 { $count } 处残留树脂
hollow-trapped-note = 每处都需要单独开孔。开启 X 光透视可查看残留树脂占据的空间。
hollow-drain-trapped = 排出残留树脂
hollow-inside = 向内
hollow-outside = 向外
hollow-inside-note = 壳壁向内延伸，外表面保持不变。
hollow-outside-note = 壳壁向外延伸，形成模型的模具。
hollow-bottom-through = 底部开口
hollow-fact = 壁厚 { $value } mm
hollow-nothing-done = 尚未抽壳
hollow-bottom-through-note = 壳壁向内延伸，同时切除模型底面，空腔无需另开排液孔即可排液。模型从打印平台取下前，底部开口仍被平台封住，请在靠近顶部的位置开一个小排气孔。
hollow-shell-help = 抽壳可节省树脂并减小离型力。壁厚是抽壳后保留的外壳厚度，大多数部件适合约 2 mm 的壁厚。空腔需要开排液孔，否则残留树脂可能导致部件日后开裂。
hollow-wall = 壁厚
hollow-precision = 精度
hollow-precision-note = 精度决定空腔表面的平滑程度，使用间距为 { $lattice } mm 的点阵计算，与层厚无关。
hollow-empty = 空腔内不做填充。
hollow-hive = 蜂窝
hollow-grid = 网格
hollow-scaffold = 桁架
hollow-cell = 单元
hollow-cell-hive = 六边形直径
hollow-cell-grid = 单元宽度
hollow-density = 密度
hollow-infill-walls-are = 填充壁厚为 { $mm } mm。
hollow-infill-struts-are = 支杆粗细为 { $mm } mm。
hollow-infill-thin = 填充结构厚度仅为 { $mm } mm，太薄而无法打印。请增大单元尺寸或提高密度。
hollow-walled-note = 填充单元垂直于打印平台，单元之间通过多排圆孔连通，让树脂逐格流向排液孔。
hollow-scaffold-note = 支杆沿立方体的棱边排列，立方体以一个顶点朝下。每根支杆都倾斜放置，既不会从半空开始打印，又能提供侧向支撑。
hollow-blocker-fit = 适应局部厚度
hollow-blocker-fixed = 固定尺寸
hollow-blocker-fit-note = 每个实心区都会填满点击位置，厚度与该处的模型厚度一致。
hollow-blocker-reach = 伸入空腔的深度
hollow-blocker-reach-note = 每个实心区穿过壳壁后向空腔内延伸的距离。
hollow-clear-blockers = 清除 { $count } 个实心区
hollow-hollow = 抽壳
hollow-hollowing = 正在抽壳
hollow-hollowed = 已抽壳
hollow-resin-saved = 节省的树脂
hollow-coarsened = 此模型所需的内存超出限额，已改用间距为 { $lattice } mm 的点阵生成空腔。
hollow-stale = 参数已更改，请重新抽壳以更新结果。
hollow-make-solid = 恢复实心

## panels/inspector/print_settings.rs

print-bottom-layers = 底层数
print-exposure = 曝光
print-bottom-exposure = 底层曝光
print-light-off = 灯灭延迟
print-before-lift = 抬升前
print-after-lift = 抬升后
print-after-retract = 回程后
# Heading over the bottom layers' own rests, beneath every layer's.
print-bottom-rests = 底层
print-lift = 抬升
print-lift-speed = 抬升速度
print-retract-speed = 回程速度
print-use-profiles = 使用配置中的设置
print-exposure-help = 屏幕对每一层的照射时长。曝光过短可能导致薄处无法成型或层间分离，过长则会使细节膨胀、孔洞闭合。底层曝光时间较长，便于打印件粘牢在平台上。过渡层的曝光时间逐层缩短，直至达到普通层的曝光时间。
print-waiting-help = 暂停可让树脂恢复平稳。灯灭延迟是每层曝光前的等待时间，静置时间则分别设在曝光后、抬升至最高点后和平台回程后。延长等待时间有利于使用高黏度树脂或打印大面积层，但会增加打印耗时。
print-motion-help = 每层曝光后，平台会抬升，使该层脱离离型膜，然后回程。降低抬升速度可使离型更平缓，适合面积较大或易损的层。抬升高度也要足以让打印层完全脱离离型膜。
print-motion-waits = 运动与等待
print-motion = 运动
print-carried = 已根据 { $from } µm 层厚下的曝光时间 { $exposure } s 换算为 { $to } µm 层厚下的曝光时间。
print-transition = 过渡
print-transition-layers = 过渡层数
print-transition-type = 过渡类型
print-linear = 线性
print-step = 层间步长
print-resting = 静置
print-no-light = 普通层光源功率为 0，无法固化。
print-no-light-bottom = 底层光源功率为 0，无法固化。
print-no-lift = 平台在层间不抬升，打印层无法脱离离型膜。
print-no-lift-bottom = 打印底层时平台在层间不抬升，底层无法脱离离型膜。
# $lift and $retract carry their unit.
print-uneven = 平台在层间抬升 { $lift }，回程 { $retract }。回程距离必须与抬升距离相同。
print-uneven-bottom = 打印底层时平台在层间抬升 { $lift }，回程 { $retract }。回程距离必须与抬升距离相同。
# The file keeps exposures in coarse steps; $format is its extension.
print-rounded = .{ $format } 文件的曝光时间精度有限，设置的 { $asked } s 将按 { $stated } s 写入文件并用于打印。
print-rounded-bottom = .{ $format } 文件的底层曝光时间精度有限，设置的 { $asked } s 将按 { $stated } s 写入文件并用于打印。

## panels/inspector/relief.rs

relief-tile-size = 平铺单元大小
relief-angle = 角度
relief-depth = 深度
relief-precision = 精度
relief-builtins = 纹理
relief-texture-leather = 皮革纹
relief-texture-matte = 磨砂纹
relief-texture-carbon = 碳纤维编织纹
relief-texture-weave = 篮编纹
relief-texture-honeycomb = 蜂窝纹
relief-texture-hex-blocks = 六边形块
relief-texture-reptile = 鳞纹
relief-texture-ripples = 水波纹
relief-texture-wood = 木纹
relief-texture-bark = 树皮纹
relief-texture-stone = 石纹
relief-texture-rock = 岩石纹
relief-invert = 反转图像明暗
relief-smoothing = 平滑度
relief-symmetric = 以中灰为基准对称起伏
relief-hold = 保持平整
relief-hold-bottom = 朝下的面
relief-hold-top = 朝上的面
relief-hold-note = 朝向与平台方向或竖直向上方向的夹角在设定范围内的面保持原状，浮雕止于这些面的边缘。设为零则不保留任何面。
relief-paint = 应用区域
relief-paint-brush = 涂绘浮雕区域
relief-paint-note = 在模型上涂绘任意面后，只有涂绘的面会显示并压印纹理，其余部分保留原有网格。
relief-paint-clear = 清除涂绘区域
relief-nothing-painted = 尚未涂绘压印区域。请涂绘要应用纹理的区域，或关闭画笔以压印整个模型。
relief-image = 图像
relief-image-note = 将模型自带的纹理转为立体形状。白色使表面向外凸起，黑色使表面保持原位。也可以选择下方的纹理或自己的图片，平铺到任意模型上。
relief-picture-size = { $width } × { $height } px
relief-choose-another = 重新选择
relief-choose-picture = 选择图片
relief-own = 模型自带纹理
relief-own-none = 平台上的模型均无自带纹理，点击方框选择纹理
relief-own-textures = 使用模型自带纹理
relief-tiling-note = 从三个方向将图片投射到模型上，每个面使用与其朝向最接近的投影。
relief-lattice-note = 按 { $lattice } mm 的网格间距雕刻浮雕，并以相同间距重新划分整个模型的网格。深度为负值时，纹理向内凹陷。
relief-no-texture = 平台上没有纹理。纹理从打开的模型文件中读取，压印后即移除。
relief-textures =
    { $count ->
        [1] 纹理
       *[other] { $count } 个纹理
    }
relief-cancelled = 已取消压印
relief-press = 压印
relief-pressing-status = 正在压印浮雕
text-words = 文字
text-words-hint = 输入文字，按回车键换行
text-reading-fonts = 正在读取本机已安装的字体…
text-find-family = 查找字体
text-no-family = 已安装的字体中没有此名称
text-raised = 凸起
text-sunk = 凹陷
text-height = 字高
text-depth = 深度
text-angle = 角度
text-flat = 平面
text-follow = 贴合表面
text-shape-note = 文字以点击处的表面为基准，按设定深度凸起或凹陷，仅在该深度范围内贴合表面。即使在曲面上，文字也保持平直。
text-follow-note = 每个字符都会随下方的表面弯曲，无论曲面如何起伏，各处凸起或凹陷的深度都相同。
text-click-note = 点击模型放置文字。
text-stamping = 正在刻字
text-cancelled = 已取消刻字
text-nothing-under = 此处没有可刻字的模型
text-done = 已在 { $name } 上刻字
text-bad-font = 无法读取此字体：{ $reason }
text-missing-glyph = 此字体缺少字符 { $character } 的字形
text-blank = 未输入文字
text-too-long = 文字超出单个标签的 { $most } 个字符上限
text-bad-size = 请设置字高和深度
text-off-the-model = 在此位置，文字未落在模型表面上
relief-mode-texture = 纹理
relief-mode-text = 文字
relief-mode-combine = 组合
relief-mode-texture-note = 将纹理或图片压印到平台上的模型表面。
relief-mode-text-note = 在模型上点击的位置添加凸起或凹陷的文字。
relief-mode-combine-note = 将所选模型合为一体，从一个模型中减去另一个，或只保留重叠部分。
text-lettering = 刻字
boolean-operation = 运算
boolean-models = 模型
boolean-none-picked = 尚未选择模型。
boolean-models-note = 按选择顺序排列。点击选中模型，按住 Shift 或 Cmd 键再点击可追加选择。
boolean-models-note-touch = 按选择顺序排列。开启模型上方的“多选”，然后依次轻触要组合的模型。
boolean-role-kept = 保留
boolean-role-taken-out = 减去
boolean-role-joined = 合并
boolean-role-shared = 保留重叠部分
boolean-union = 并集
boolean-difference = 差集
boolean-intersection = 交集
boolean-union-note = 将所选模型合为一个模型，保留所有模型占据的空间。
boolean-difference-note = 从最先选中的模型中减去其余所选模型。
boolean-intersection-note = 仅保留所有所选模型共同重叠的部分。
boolean-combine-none = 组合
boolean-combine = 组合 { $count } 个模型
boolean-combining = 正在组合模型
boolean-cancelled = 已取消组合
boolean-pick-two = 按住 Shift 或 Cmd 键，在平台上选择至少两个模型进行组合。
boolean-pick-two-touch = 开启模型上方的“多选”，然后轻触至少两个模型进行组合。
boolean-not-solid = 模型不是封闭实体，无法精确切割，请先修复
boolean-nothing-left = 组合后没有剩余部分
boolean-failed = 无法组合模型：{ $reason }
boolean-done = 已将 { $count } 个模型组合为 { $name }
boolean-done-sampled = 由于存在未封闭的模型，已按 { $lattice } mm 的网格间距将 { $count } 个模型组合为 { $name }
job-thread-stopped-boolean = 组合线程在任务完成前已停止
job-thread-stopped-cut = 切割线程在任务完成前已停止
job-thread-stopped-split = 拆分线程在任务完成前已停止
job-thread-stopped-measure-walk = 测量线程在任务完成前已停止
job-thread-stopped-plugs = 切割孔塞的线程在任务完成前已停止
job-thread-stopped-drill = 开孔线程在任务完成前已停止
job-thread-stopped-text = 刻字线程在任务完成前已停止
job-model-changed = 处理期间 { $name } 发生了变化，已丢弃处理结果
# Said after a relief, text or combination on a hollow model.
cavity-kept = 已保留原有空腔。
cavity-cut-again = 由于模型是模具、底部敞开或抽壳后调整过尺寸，已重新切出空腔。

## app_menu.rs
# The menu macOS shows under the app's name; its rows use the words macOS gives them.

app-menu-about = 关于 Encrust
app-menu-settings = 设置…
app-menu-check-for-updates = 检查更新…
app-menu-services = 服务
app-menu-hide = 隐藏 Encrust
app-menu-hide-others = 隐藏其他
app-menu-show-all = 全部显示
app-menu-quit = 退出 Encrust
app-menu-full-screen = 进入全屏幕
app-menu-window = 窗口
app-menu-minimise = 最小化
app-menu-zoom = 缩放
app-menu-bring-all-to-front = 前置全部窗口
app-menu-help = 帮助
# Opens the list of what Encrust can do, a page in the browser.
app-menu-encrust-help = Encrust 帮助
# Opens the sheet named by report-title.
app-menu-report = 报告问题…

## panels/title_bar.rs

menu-file = 文件
menu-edit = 编辑
menu-view = 视图
chip-machine = 打印机，{ $name }
chip-resin = 树脂，{ $name }
chip-machine-tooltip = 用于打印此平台的打印机
chip-resin-untuned = 树脂，尚未在此打印机上测量
chip-resin-tooltip = 树脂
chip-layers = { $layer } µm · { $exposure } s
chip-settings = { $tool }，{ $summary }
find-button = 查找
find-tooltip = 查找工具、操作或模型
# Tooltip of the button on a phone's top bar that opens the File, Edit and View menus.
bar-menu = 菜单
# Tooltip of the "⋯" button on a phone's top bar: Redo, Find, Settings, Report a problem.
bar-more = 更多
bar-source = 源代码
bar-source-tooltip = Encrust 是按 AGPL-3.0 许可发布的自由软件，点击查看其源代码
bar-close = 关闭
bar-restore = 还原
bar-maximise = 最大化
bar-minimise = 最小化
bar-restart-to-update = 重启以更新
bar-restart-tooltip = 关闭窗口并启动新版本
bar-update-tooltip = 新版本已发布，点击查看更新内容
bar-update-percent = 正在更新 · { $percent } %
update-sheet-title = 更新
update-sheet-from-to = { $from } → { $to }
update-group-new = 新增内容
update-released = 发布于 { $when }
update-size = { $mb } MB
update-later = 稍后
update-downloading-of = 正在下载 · { $got } / { $total } MB
update-downloading = 正在下载 · { $got } MB
update-time-left = 约剩 { $seconds } 秒
update-step-download = 下载
update-step-verify = 验证签名
update-step-install = 安装
update-cancel = 取消
notice-release-out = Encrust { $version } 已发布
app-version = Encrust { $version }
name-numbered = { $name } { $number }
name-and-detail = { $name }，{ $detail }
value-percent = { $value }%
printer-last-print = { $how }：{ $file }
notice-release-and-more = { $first }，另有 { $count } 项
notice-what-is-new = 更新内容
notice-release-later = 稍后处理，更新按钮会保留在顶栏
updates-release-found = 发现新版本
updates-looking-block = 正在检查更新
updates-every-change = 全部更改
updates-and-more = 另有 { $count } 项。
updates-last-looked = 上次检查时间：{ $when }
bar-beta = 测试版
bar-beta-tooltip = Encrust 处于测试阶段，点击反馈问题
menu-new-plate = 新建打印平台
menu-new-project = 新建项目
menu-open-project = 打开项目…
menu-open-recent = 打开最近使用的文件
menu-save-project = 保存
menu-save-project-as = 另存为…
menu-export-models = 导出模型…
menu-export-without-supports = 导出不含支撑的模型…
# Why Export models cannot run.
menu-exporting-already = 正在导出模型
menu-export-supports-growing = 仍在生成支撑
menu-open-model = 添加模型…
menu-open-test-print = 测试打印
menu-import-machine = 打印机配置…
menu-import-resin = 树脂配置…
menu-machine-and-resin = 打印机和树脂…
# Downloads the extension that lets a chat client on this computer prepare models with Encrust, and opens it, which installs it.
menu-chat-extension = 配合 AI 聊天客户端使用…
menu-settings = 设置…
menu-quit = 退出 Encrust
menu-nothing-recent = 尚未打开过文件
menu-arrange-plate = 排列平台上的模型
menu-auto-orient-plate = 自动调整平台上模型的朝向
menu-prepare = 打印准备
menu-move-to-plate = 移至打印平台
menu-frame-view = 适配视图
menu-plate-grid = 平台网格
menu-xray = X 光透视模型
menu-render = 预览打印效果
menu-depth-of-field = 打印效果预览景深
menu-supports = 支撑
# View menu: how the supports are shown. Whole turns to tips alone while the view is from under the plate.
menu-supports-whole = 完整显示
menu-supports-tips = 仅显示支撑头
# A ball on each contact and a line along the way its tip leaves the model.
menu-supports-contacts = 接触点和方向
# View tools: the supports button's tooltip in each of its three states; a click steps to the next.
view-supports-whole = 完整显示支撑
view-supports-tips = 仅显示支撑头
view-supports-contacts = 仅显示支撑的接触点和方向
menu-orthographic = 正交视图
menu-import = 导入
menu-clear-recent = 清空列表
menu-slicing-already = 已有一个平台正在切片
# File menu: a file sliced earlier, by Encrust or another program, sent unchanged to the plate's printer.
menu-send-file = 发送切片文件…
# Tooltip of menu-send-file: the plate's printer, named; the file is picked after the click.
menu-send-file-to = 文件将原样发送到 { $name }。
menu-pick-first = 请先选择模型
menu-plate-empty = 打印平台为空
menu-camera = 相机
menu-camera-perspective = 透视
menu-camera-orthographic = 正交
menu-show = 显示

## panels/support_fields.rs

support-contact = 接触直径
support-bite = 接触深度
# How wide a sphere tip is where its cone leaves the ball.
support-neck = 颈部直径
support-length = 长度
support-diameter = 直径
support-clearance = 间隙
support-trunk-cap = 主干直径上限
support-thickness = 厚度
support-flare = 扩口宽度
support-upper-depth = 上端接触深度
support-lower-depth = 下端接触深度
support-max-length = 最大长度
support-branch-angle = 分支角度
support-merge-within = 合并距离
support-longest-strut = 斜杆最大长度
support-tips-per-trunk = 每根主干的支撑头数
support-margin = 外扩距离
support-wall-slope = 侧壁坡度
support-span = 跨度
support-first-at = 起始高度
support-every = 高度间隔
support-lift = 抬升高度
support-overhang = 悬垂角度
support-contact-spacing = 接触点间距
support-steep-contact-spacing = 陡面接触点间距
support-density = 密度
support-edge-offset = 边缘偏移
support-group-top = 顶部
support-group-pillar = 支撑柱
support-group-bottom = 底部
support-group-small-pillar = 小支撑柱
support-group-branching = 分支
support-group-grid = 网格
support-group-raft = 底筏
support-group-bracing = 交叉支撑
support-group-automatic = 自动
support-shape-plane = 平面
support-shape-sphere = 球面
support-foot-round = 圆形
support-foot-tapered = 锥形
support-foot-prism = 棱柱形
support-foot-cube = 立方体
support-foot-skate = 滑板形
support-land-on-model = 允许支撑落在模型上
support-land-on-model-off = 如果支撑下方有模型，支撑会斜向一侧落在平台上，无法落在平台上时则取消该支撑。部件上不会留下固化的底脚。
support-thin-down = 缩细这类支撑柱
support-thin-down-off = 落在模型上的支撑与常规支撑柱一样粗。
support-small-pillar-note = 用于连接模型上两处表面的支撑。两端都嵌入表面，较长的支撑仍采用常规直径。
support-no-branching = 每个支撑头都有独立的支撑柱。
support-no-grid = 主干位置由支撑头的汇合位置决定。
support-no-raft = 底脚直接落在平台上。
support-no-bracing = 各根主干相互独立。
support-tip-help = 只有支撑头接触模型。接触直径越大，支撑越牢固，留下的痕迹也越大。接触深度决定支撑头嵌入模型的深度，可防止打印过程中脱落。长度指从支撑头尖端到支撑柱的锥段长度。
support-neck-help = 颈部是锥段与球体的交界处，通常也是支撑头最细、最先断开的位置。加粗颈部可增强支撑力，模型上的痕迹大小不变。
support-body-widths-help = 直径决定支撑柱的粗细。支撑柱越粗，刚性越强，消耗的树脂也越多。间隙是支撑（含支撑头）与周围各表面保持的距离，可防止支撑固化时粘在部件上。空间不足时，支撑会更靠近表面。“生成支撑”按钮的提示会显示这类支撑的数量。主干直径上限规定了主干底部能加粗到的最大直径。
support-foot-help = 底脚将支撑固定在平台上。底脚越宽、越厚，附着越牢，也越难取下。锥形和滑板形底脚的边缘便于插入铲刀。扩口宽度决定支撑柱在连接底脚前扩展到多宽。
support-branching-help = 相邻支撑头像树枝一样汇入同一根主干，可减少支撑柱数量、树脂用量和平台上的痕迹。分支角度越大，能合并的支撑头越多，分支也越倾斜。间距超过合并距离的支撑头各用独立的支撑柱。
support-grid-help = 每根主干都落在平台的方形网格节点上。支撑头以 45° 角斜向最近的节点，同一节点的支撑头共用一根主干。这样支撑排列整齐，斜撑分布均匀，便于成排剪除。找不到合适节点的支撑头按未启用网格时的方式布置。
support-grid-spacing = 间距
support-raft-help = 底筏垫在支撑与平台之间，将离型力分散到整个底面，方便整体取下。网格式可减小对平台的吸附力，连接式将各底脚下的垫片连在一起。外扩距离决定底筏超出模型边缘的距离。倾斜侧壁可增强附着力，也便于撬起底筏。
support-bracing-help = 斜撑将较高的主干连在一起，防止每层离型时主干晃动。跨度是斜撑能跨越的最大间距。起始高度和高度间隔分别决定第一层斜撑的高度和各层之间的距离。每对主干的顶部和底部各占若干层，其余为中部。之字形每层用一根斜杆，交叉形每层用两根。高主干顶部悬空时会加侧撑。高出最上层斜撑的部分达到“双侧撑高度差”时加两根，高出倒数第二层斜撑的部分达到“单侧撑高度差”时加一根。
support-held-up-help = 悬垂角度是表面偏离竖直方向多大角度后需要支撑的阈值。90° 表示水平朝下的面，角度设得越小，支撑越多。接触点间距用于水平朝下的面，陡面接触点间距用于刚超过悬垂角度的面。介于两者之间的面按角度调整间距。密度是支撑数量的倍数，设为 1 时采用 Encrust 估算的所需数量。
support-edge-offset-help = 边缘偏移让自动生成的支撑头进一步远离面边缘，防止拆除支撑时崩边。部件过窄时仍会生成支撑头，并尽量靠内布置。最大偏移量为按密度调整后接触点间距的一半。
support-lift-help = 模型底部离平台的高度。模型下方需要留出支撑空间。最初几层与平台粘得最牢，因此直接在平台上打印的部件很难取下。
support-raft = 在底脚下添加底筏
support-raft-skates = 滑板式
support-raft-grid = 网格式
support-raft-connected = 连接式
support-raft-hull = 凸包
support-raft-rectangle = 矩形
support-bracing = 为高主干添加斜撑
support-bracing-fine-tune = 微调：逐项设置参数，停用预设
support-bracing-preset-none = 当前使用自定义参数。选择预设可重新设置所有参数。
support-bracing-standard = 标准
support-bracing-strong = 加强
support-bracing-tall = 高件
support-bracing-small = 小件
support-bracing-standard-help = 从下到上采用之字形，仅顶层采用交叉形。适合大多数部件。
support-bracing-strong-help = 从底脚开始全程采用交叉形。适合较重的部件。
support-bracing-tall-help = 顶部两层和底部一层采用交叉形，中间采用之字形，斜杆在主干允许的范围内尽量加粗。适合较高的部件。
support-bracing-small-help = 全程采用细斜杆交叉支撑。适合小型部件。
support-brace-top = 顶部
support-brace-top-levels = 顶部层数
support-brace-middle = 中部
support-brace-bottom = 底部
support-brace-bottom-levels = 底部层数
support-brace-zigzag = 之字形
support-brace-cross = 交叉形
support-buttress = 为高主干添加侧撑
support-buttress-pair-above = 双侧撑高度差
support-buttress-one-above = 单侧撑高度差

## panels/settings/supports.rs

support-table-auto = 自动确定尺寸
support-tab-off = 关闭
settings-save = 保存
support-save-first = 请先保存配置。此操作使用上次保存的版本。
unsaved-title = 要保存对 { $name } 的更改吗？
unsaved-what = 对此配置的更改尚未保存。
unsaved-discard = 放弃更改
support-table-manual = 手动
support-table-tip = 支撑头
support-table-spacing = 间距
support-cannot-add = 无法添加支撑配置
support-pick-profile = 请选择支撑配置。
support-reset = 重置为默认值
support-reset-shipped-help = 重置为默认值会将所有参数恢复为当前版本随附的配置值，并保留配置名称。如果仍使用原名，配置将随软件更新。琥珀色数值表示尚未保存，点击旁边的箭头可恢复已保存的值。重置操作可以撤销。
support-reset-auto-help = 重置为默认值会将所有参数恢复为当前版本随附的自动配置值，此后配置将随软件更新。琥珀色数值表示尚未保存，点击旁边的箭头可恢复已保存的值。重置操作可以撤销。
support-reset-stock-help = 重置为默认值会将参数恢复为新建配置时的初始值，并保留配置名称。重置操作可以撤销。
support-cannot-save = 无法保存支撑配置

## panels/inspector/shape.rs

shape-part = 部件
shape-regular = 常规
shape-raft-own = 此模型使用项目自带的独立底筏。
shape-raft-plate = 平台上的所有模型共用此底筏。
shape-use-plate-raft = 使用平台底筏
shape-use-profile-raft = 使用 { $name } 的底筏
shape-save = 保存
shape-save-tooltip = 用当前参数覆盖原配置
shape-save-as-new = 另存为新配置
shape-saved = 已保存支撑配置
# A menu item under Save: the group's profile was saved again, here or in Settings, since its supports were built.
shape-take-up-saved = 更新为已保存的配置
shape-taken-up = 已更新为已保存的配置，并保留在平台上修改过的参数
shape-cannot-take-up = 无法更新为已保存的配置

## panels/support_diagram.rs

diagram-tip = 支撑头
diagram-body = 柱身
diagram-base = 底脚
diagram-raft = 底筏
diagram-brace = 斜撑
diagram-no-branching = 无分支
diagram-no-raft = 无底筏
diagram-every = 每隔 { $value }
diagram-first = 起始高度 { $value }
diagram-no-bracing = 无斜撑
diagram-brace-bottom = 底部
diagram-brace-middle = 中部
diagram-brace-top = 顶部
diagram-max = 最大 { $value }
diagram-model = 模型
diagram-plate = 平台

## settings/recipes.rs

recipes-nothing-open = 未打开任何方案
recipes-built-in-why = 内置方案无法修改或删除。复制后即可自定义。
recipes-cannot-save = 无法保存方案
recipes-unreadable-why = 方案文件有错误
# The name a copy of a recipe starts with.
recipes-copy-name = { $name } 副本
# The name a new recipe starts with; numbered when one is already called that.
recipes-new-name = 新方案
recipes-new-name-numbered = 新方案 { $number }

## panels/settings/recipes.rs

recipes-table-recipe = 方案
# Where a recipe is kept: one of the built-in ones, or the user's.
recipes-table-kept = 类型
recipes-table-steps = 步骤
recipes-kept-built-in = 内置
recipes-kept-yours = 自定义
recipes-kept-broken = 有错误
recipes-fix-first = 请先修正标红的内容再保存。
recipes-saved = 已保存方案 { $recipe }

## panels/settings/recipes/form.rs

recipes-built-in = 内置方案
recipes-built-in-how = 复制此方案后即可修改副本。
recipes-block-recipe = 方案
recipes-block-recipe-help = 方案名称显示在“打印准备”列表中。变量是可用于步骤条件和设置的自定义数值，例如抽壳至少能节省多少树脂时才对模型抽壳。
recipes-does-not-run = 请先修正错误才能运行方案
recipes-var-value = 值
recipes-var-remove = 移除变量
recipes-var-add = 添加变量
# The tooltip of the + before, between and after the steps, which adds one there.
recipes-step-add = 添加步骤
recipes-no-steps = 此方案尚无步骤。

## panels/settings/recipes/chain.rs

# The tooltip of the grip a step is dragged by to another place in the list.
recipes-step-drag = 拖动以移动步骤
# What a folded step says of itself, each its own part of one line.
recipes-summary-off = 已关闭
recipes-summary-when = 当 { $condition } 时
recipes-summary-skips = 失败时跳过
recipes-summary-set = 已更改 { $count } 项设置
recipes-summary-rules = { $count } 条规则

## panels/settings/recipes/step.rs

recipes-step-help = 步骤按列表顺序运行，每一步都在前面步骤处理后的模型上继续操作。“运行条件”用于判断模型是否满足要求，例如 saves_ml >= 30。留空则始终运行此步骤。“失败时”决定步骤失败后停止运行还是跳过此步骤。未指定的设置使用默认值。数值和开关状态也可用表达式计算。规则在条件成立时更改设置，仅使用第一条匹配的规则。
recipes-step-up = 上移步骤
recipes-step-down = 下移步骤
recipes-step-remove = 移除步骤
# A condition: the step runs when it holds.
recipes-when = 运行条件
recipes-stop-if = 停止条件
recipes-message = 消息
recipes-on-fail = 失败时
recipes-on-fail-stop = 停止
recipes-on-fail-skip = 跳过
recipes-retry = 为发现的孤岛补加支撑
# A condition: the islands are supported again while it holds.
recipes-retry-while = 重试条件
recipes-retry-max = 最大尝试次数
# Rules that choose other settings for the step.
recipes-choose = 规则
recipes-rule-remove = 移除规则
recipes-rule-add = 添加规则
# What an empty condition box says: the step runs always.
recipes-when-empty = 始终运行
# What an empty Stop if box says: the gate never stops the run.
recipes-stop-if-empty = 从不停止
recipes-retry-while-empty = 例如 islands > 0
recipes-rule-when-empty = 例如 height_mm > 120
recipes-conditions-help = 条件可用 < <= > >= == != 比较变量值与数字，用 &&（与）、||（或）和 !（非）组合判断，还可用 + - * / 以及 min、max、abs 和 clamp 进行计算。点击条件旁的按钮可查看所有可用值。
recipes-step-help-repair = 修复会封闭网格孔洞并将面转向外侧，使网格可供切片。“方法”决定修复的彻底程度。
recipes-step-help-orient = 调整朝向会旋转平台上的模型。“目标”决定优先减少支撑、降低离型力还是缩短打印时间。“最大倾角”限制模型的倾斜程度。
recipes-step-help-hollow = 抽壳会挖空模型内部，保留指定厚度的外壁，以节省树脂。
recipes-step-help-drain = 排液孔让树脂从空心模型中流出。可自动搜索有效的开孔位置，也可在指定点开孔。
recipes-step-help-supports = 按支撑配置在模型下方添加支撑。
recipes-step-help-check = 检查会对整个平台切片，查找孤岛、残留树脂和离型力过大的情况。检查后才能在条件中使用 islands、peel_n 和 support_ml。
recipes-step-help-arrange = 排列会按指定间距在平台上布置模型。
recipes-step-help-save = 保存会将整个平台的切片文件写入指定文件夹，也可将文件发送到打印机。
recipes-step-help-gate = 满足“停止条件”时，方案停止运行并显示指定消息。
recipes-step-help-pause = 暂停会显示指定消息，等待你点击“继续”。

## panels/settings/recipes/setting.rs

recipes-setting-set = 设置
recipes-setting-default = 重置为默认值
recipes-setting-expression = 用表达式计算
# Said of a setting left out of a step: the engine's default stands.
recipes-setting-left-out = 默认值
recipes-point-remove = 移除点
recipes-point-add = 添加点
recipes-set-method = 方法
recipes-set-goal = 目标
recipes-set-max-tilt = 最大倾角
recipes-set-clean-surface = 表面光洁
recipes-set-wall = 壁厚
recipes-set-mode = 模式
recipes-set-infill = 填充
recipes-set-keep-solid = 厚度低于此值时保持实心
# Where the drain holes go: found by the search, or at the points given.
recipes-set-at = 开孔位置
recipes-set-points = 指定点
recipes-set-diameter = 直径
recipes-set-depth = 深度
recipes-set-vent = 排气孔
recipes-set-plugs = 孔塞
recipes-set-profile = 支撑配置
recipes-set-cavity = 空腔内支撑
recipes-set-spacing = 间距
recipes-set-only-in-the-way = 仅移动挡路的模型
recipes-set-drill-cups = 为吸盘开孔
recipes-set-hold-levers = 支撑脆弱细颈
recipes-set-folder = 文件夹
recipes-set-name = 文件名
recipes-set-send = 发送到打印机
# What an empty expression box says.
recipes-expression-empty = 例如 height_mm / 50
recipes-word-repair = 修复
recipes-word-close-holes = 封闭孔洞
recipes-word-wrap = 包裹
recipes-word-deep = 深度修复
recipes-word-auto = 自动
recipes-word-fewest-supports = 支撑最少
recipes-word-least-peel = 离型力最小
recipes-word-shortest-print = 打印时间最短
recipes-word-inside = 向内
recipes-word-outside = 向外
recipes-word-open-floor = 底部开口
# Drain holes drilled at the points the recipe gives.
recipes-word-points = 在指定点开孔

## panels/settings/recipes/names.rs

# Headings of the names a condition can read.
recipes-names-model = 模型
recipes-names-measured = 检查后可用
recipes-names-yours = 自定义变量
recipes-names-functions = 函数
recipes-names-your-value = 自定义变量，值为 { $value }
recipes-names-min = 取两者中的较小值
recipes-names-max = 取两者中的较大值
recipes-names-abs = 绝对值
recipes-names-clamp = 限制在指定范围内
recipes-names-height = 高度（mm）
recipes-names-width = 宽度（mm）
recipes-names-depth = 深度（mm）
recipes-names-volume = 体积（ml）
recipes-names-surface = 表面积（cm²）
recipes-names-faces = 面数
recipes-names-sound = 网格无缺陷
recipes-names-defects = 网格缺陷数
recipes-names-turned = 已手动旋转
recipes-names-hollow = 模型为空心
recipes-names-saves-ml = 抽壳节省的树脂量（ml）
recipes-names-saves-share = 抽壳节省的树脂比例
recipes-names-worth-hollowing = 值得抽壳
recipes-names-fits = 未超出成型范围
recipes-names-trapped = 计入排液孔后仍有残留树脂的空腔数
recipes-names-islands = 无支撑的孤岛数
recipes-names-peel = 离型膜承受的最大离型力（N）
recipes-names-support-ml = 支撑树脂用量（ml）

## panels/settings/presets.rs

presets-depth = 深度
presets-taper = 锥度
presets-empty =
    { $kind ->
        [hollow] 暂无抽壳配置。可在工具的“配置”一行保存配置，或导入配置。
       *[drain] 暂无排液孔配置。可在工具的“配置”一行保存配置，或导入配置。
    }
presets-open-tool =
    { $kind ->
        [hollow] 打开抽壳工具
       *[drain] 打开排液工具
    }
presets-none = 无
presets-cannot-rename = 无法重命名配置

## panels/inspector/presets.rs

presets-unsaved = 未保存
presets-edited = · 已编辑
presets-new-name = 我的设置
presets-none-saved = 尚未保存任何配置
presets-delete-named = 删除 { $name }
presets-deleted =
    { $kind ->
        [hollow] 已删除抽壳配置
       *[drain] 已删除排液孔配置
    }

## panels/settings/machines/resins.rs

resins-type = 类型
resins-layer = 普通层
resins-bottom = 底层
resins-every = 所有树脂
resins-by-hand = 按瓶身或树脂厂商网站上的说明填写曝光和层参数
resins-add = 添加树脂
resins-from-file = 选择为此打印机生成的切片文件（.goo、.ctb 等）或树脂配置（.cfgx、.ini），也可将文件拖到此处
resins-import = 导入树脂
resins-all-types = 所有类型
resins-from-pool = 从树脂库选择
resins-delete = 删除此树脂
resins-all-here = 你的所有树脂都已添加到此打印机。
resins-none-here = 此打印机尚未添加树脂。点击上方的“添加树脂”即可添加。
resins-row-in-hand = 当前平台使用此树脂打印。双击可编辑。
resins-row = 双击可编辑。
resins-take-off = 从此打印机移除
resins-use = 使用此树脂

## files.rs

filter-model = 模型
filter-mesh = 网格
filter-sliced = 切片文件
filter-model-or-project = 模型或项目
filter-project = Encrust 项目
filter-printer-profile = 打印机配置
filter-resin = 树脂配置或切片文件
filter-picture = 图片
filter-profile = 配置

## panels/settings/resin.rs

resin-density = 密度
resin-layer-height = 层厚
resin-bottom-lift-speed = 底层抬升速度
resin-bottom-retract-speed = 底层回程速度
resin-buffer = 缓冲
resin-buffer-help = 打印机固件自动控制低速缓冲段。平台靠近料槽时，在设定的高度范围内以缓冲速度移动，随后等待一段时间再曝光。缓冲参数会写入文件，初始值由打印机厂商提供。
resin-buffer-on = 启用缓冲
resin-buffer-height = 缓冲高度
resin-buffer-speed = 缓冲速度
resin-buffer-light-off = 缓冲后等待时间
resin-bottom-light-off = 底层灯灭延迟
resin-resin = 树脂
resin-exposure-on = { $printer } 的曝光设置
resin-waits = 等待时间
resin-compensation = 补偿
resin-cannot-save = 无法保存树脂
resin-cannot-rename = 无法重命名树脂
resin-colour = 颜色
resin-per = 每
resin-per-kg = kg
resin-per-litre = l
resin-light-off-delay = 灯灭延迟
resin-rest-times = 静置时间
resin-waits-note = 等待时间会计入打印时间并写入文件。
resin-carried = 根据层厚 { $from } mm 时的曝光时间 { $exposure } s 换算至层厚 { $to } mm。
resin-light-power = 光源功率
resin-bottom-power = 底层光源功率
resin-transition-note = 线性过渡：每层曝光时间比下方一层缩短 { $step } s。
limit-takes-between = 此打印机支持 { $low }–{ $high } { $unit }。
limit-takes-from = 此打印机支持的最小值为 { $low } { $unit }。
limit-takes-up-to = 此打印机支持的最大值为 { $high } { $unit }。
limit-advised-between = 厂商建议范围为 { $low }–{ $high } { $unit }。
limit-advised-from = 厂商建议不低于 { $low } { $unit }。
limit-advised-up-to = 厂商建议不超过 { $high } { $unit }。
limit-why-thin-layer = 层越薄，层数越多，打印时间越长。
limit-why-few-bottom-layers = 底层过少可能导致打印件从平台脱落。

## panels/settings/resin/motion.rs

# A group heading: the plate's move up off the film after each layer.
motion-lift = 抬升
# A group heading: the plate's move back down to the film.
motion-retract = 回程
motion-bottom-lift = 底层抬升
motion-bottom-retract = 底层回程
# A distance row under Lift or Retract: the stretch of the move nearest the film.
motion-near-film = 近膜段
motion-near-film-speed = 近膜段速度
# A distance row under Lift: the stretch after the one near the film.
motion-further-up = 继续抬升段
motion-further-up-speed = 继续抬升段速度
# A distance row under Retract: the stretch before the one near the film.
motion-down = 初始回程段
motion-down-speed = 初始回程段速度
# Column headings over a motion group's boxes: how far a stretch runs, and how fast.
motion-distance = 距离
motion-speed = 速度
motion-two-speeds-help = 每次移动分两段，各用一种速度。抬升时先在离型膜附近慢速移动，再加速上升。回程时先快速下降，接近离型膜时再减速。将第二段距离（抬升时为继续抬升段，回程时为近膜段）设为 { $zero }，即可全程使用同一速度。

## panels/settings/compensation.rs

comp-every-second-layer = 每隔一层
comp-unaccounted = 每层未计入的时间
comp-shrinkage = 收缩率
comp-from-measured = 根据部件实测尺寸计算
comp-tolerance = 公差
comp-bottom-tolerance = 底层公差
comp-print-time = 打印时间
comp-from-print = 根据已完成的打印任务计算
comp-shrinkage-title = 根据部件实测尺寸计算收缩率
comp-layer-time-title = 根据打印记录计算未计入的时间
comp-shrinkage-note = 按 100 % 比例打印测试件，固化并冷却后测量。
comp-drawn = 设计尺寸
comp-measured = 实测尺寸
comp-scale = 缩放比例
comp-use-these = 使用这些值
comp-limit = 此字段允许的范围为 { $least } 至 { $most } { $unit }，因此将取值限制为 { $kept }。
comp-same-print = 两个时间须来自同一次打印。
comp-predicted = 预计时间
comp-actual = 实际时间
comp-per-layer = 每层
comp-use-this = 使用此值
comp-hours = 小时
comp-minutes = 分钟
comp-seconds = 秒

## panels/inspector/layers.rs

layers-cusp = 残留高度
layers-thinnest = 最小层厚
layers-from = 起始高度
layers-to = 结束高度
layers-thickest = 最大层厚
layers-bands = { $count } 个区间
layers-by-height = 按高度设置
layers-levels = { $count } 级灰度
layers-levels-blur = { $count } 级灰度，模糊 { $blur } px
layers-all-greys = 全部灰度
layers-all-greys-blur = 全部灰度，模糊 { $blur } px
# Aside of the "Edge smoothing" heading: the look ("Off", "8 levels") with the note that layer steps are smoothed too.
layers-with-steps = { $edges }，平滑层间台阶
layers-edge-smoothing = 边缘平滑
layers-edge-note = 在掩膜边缘使用灰度过渡，减少像素锯齿。
layers-look = 效果
layers-number = 数量
layers-anti-aliased = 抗锯齿掩膜
look-off = 关闭
look-sharp = 锐利
look-balanced = 均衡
look-soft = 柔和
look-off-line = 原始掩膜
look-sharp-line = 文字清晰
look-balanced-line = 默认效果
look-soft-line = 曲线自然
layers-by-hand = 参数已手动设置。选择一种效果即可替换这些参数。
layers-open-printer = 打开打印机设置
layers-planes = 每层采样平面数
layers-planes-note = 可保留比层厚更薄的细节，切片计算量也会增加到相应的倍数
layers-height-help = 层越薄，曲面上的台阶越不明显，但层数越多，打印时间也越长。自适应层厚会在表面弯曲处使用薄层，在平直处使用厚层。
layers-round-grey = 限制边缘灰度级数
layers-grey-levels = 灰度级数
layers-edge-blur = 边缘模糊
layers-blur-note = 模糊范围过大会使边缘内侧的壁面也变暗，通常设为一到两个像素
layers-smooth-steps = 平滑层间台阶
layers-smooth-steps-note = 悬垂边缘在该层内占的比例越小，亮度越低。这样，坡度较缓的下表面就能在层间平滑过渡。上表面仍保留台阶。
layers-thickest-reached = 实际最大层厚为 { $thickest } µm，未达到设定的 { $asked } µm，因此普通层曝光时间从 { $resin } s 调整为 { $exposure } s。
layers-adaptive = 自适应层厚
layers-adaptive-refused = 此打印机按文件头指定的固定层厚移动平台，无法为各层单独设置层厚。
layers-no-bands = 当前每层都使用树脂配置中的曝光时间。添加区间可单独设置该高度范围内的曝光时间。
layers-bands-note = 无论区间如何设置，底层始终使用树脂配置中的底层曝光时间。
layers-bands-refused = 此打印机仅读取文件头中的参数，无法按高度调整曝光时间。
layers-add-band = 添加区间
layers-band = 区间 { $index }
layers-remove-band = 移除此区间

## panels/settings/printer.rs

printer-panel-width = 曝光屏宽度
printer-panel-height = 曝光屏高度
printer-lit-width = 曝光区域宽度
printer-lit-height = 曝光区域高度
printer-volume-x = X 轴成型尺寸
printer-volume-y = Y 轴成型尺寸
printer-volume-z = Z 轴成型尺寸
printer-per-layer = 逐层设置
printer-variable-height = 可变层厚
printer-manufacturer = 厂商
printer-display = 显示屏
printer-build-volume = 成型尺寸
printer-output = 输出
printer-firmware = 固件
printer-browser-unsupported = 此浏览器不允许网页访问局域网内的打印机，将下载切片文件。Chrome 和 Edge 支持直接访问。
printer-edited-copy = 你已修改当前版本内置的打印机配置。更新软件时，已修改的字段会保留你的设置，其余字段随版本更新。
printer-use-shipped = 使用内置配置
printer-cannot-put-back = 无法恢复内置配置
printer-cannot-save = 无法保存打印机
printer-grey-min = 边缘最低灰度
printer-grey-max = 边缘最高灰度
printer-grey-range-full = 所有边缘灰度均按原值写入。
printer-grey-range-spread = 将边缘灰度的下限提高到设定的最低灰度，再将各级灰度拉伸至最高灰度。纯黑和纯白保持不变。
printer-pitch = 每像素 { $x } × { $y } µm
printer-mirror = 镜像
printer-mirror-normal = 正常（LCD）
printer-mirror-lcd = 镜像（LCD）
printer-mirror-dlp = DLP 投影仪
# "Normal", "LCD mirror" and "DLP normal" are the names a maker's slicer shows; keep them in English.
printer-mirror-normal-note = 适用于各层图像无需镜像的 LCD 屏幕，对应厂商切片软件中的 Normal。
printer-mirror-lcd-note = 适用于各层图像需左右镜像的 LCD 屏幕，对应厂商切片软件中的 LCD mirror。大多数 LCD 打印机使用此设置。
printer-mirror-dlp-note = 适用于 DLP 投影仪，对应厂商切片软件中的 DLP normal。
printer-mirror-wrong = 选错会导致打印出的模型左右颠倒。
printer-inset = 平台边距
printer-inset-min-x = −X 侧边距
printer-inset-max-x = +X 侧边距
printer-inset-min-y = −Y 侧边距
printer-inset-max-y = +Y 侧边距
printer-inset-note = 进入边距区域的模型会被标记，切片时仍会保留完整模型。
printer-per-layer-on = 逐层读取曝光和运动参数。此设置在 .goo 中称为 advance mode。
printer-per-layer-off = 各层均按文件头中的参数打印，底层的渐变过渡由打印机自动控制。
printer-variable-height-note = 关闭后，平台按文件头指定的固定层厚移动，无法使用自适应层厚切片。
printer-output-note = 为此打印机生成的切片格式，保存到文件和发送到打印机时均使用此格式。

## network.rs

network-advice-app = 如果打印机已开机，可能是 macOS 阻止了 Encrust 访问本地网络。请在“系统设置”>“隐私与安全性”>“本地网络”中允许访问。
network-advice-terminal = 如果打印机已开机，可能是 macOS 阻止了此窗口访问本地网络。从终端启动时，此窗口沿用终端的权限。可从 Terminal.app 启动，在“系统设置”>“隐私与安全性”>“本地网络”中允许终端或编辑器访问，或用 `cargo xtask app` 以应用形式运行。
network-advice-browser = 点击地址栏左侧的图标打开网站设置，允许此网页访问本地网络，然后重新扫描。
network-not-reached = 尚未连接
network-printing = { $printer } 正在打印 { $file }
network-busy = { $name } 正忙：{ $state }
network-prusa-sl1 = Prusa 打印机使用 .sl1 文件，请将此打印机的输出格式设为 .sl1。
network-sending = 正在发送到 { $name }
network-not-answering = { $name } 无响应
network-takes-no-files = { $printer } 不支持通过网络接收文件
network-lists-no-printer = { $printer } 未列出任何网络打印机
network-starting = 正在 { $name } 上启动打印 { $file }
network-sent = { $file } 已发送到 { $printer }
network-cancelled = 已取消传输
network-usb-only = 仅限 USB

## panels/settings/printer/connection.rs

connection-usb-note = 将切片结果保存为文件，再用 U 盘传到打印机。
connection-protocol = 协议
connection-printers = 打印机
connection-found = 附近发现的打印机
found-add = 添加
connection-scanning = 正在扫描…
connection-scan-again = 重新扫描
connection-add = 添加
connection-address-hint = 按地址添加，如 192.168.1.42
connection-none-listed = 尚无打印机。请在下方勾选，或按地址添加。
# In a browser, where nothing is found nearby and each printer is typed in.
connection-none-typed = 尚无打印机。请按地址添加打印机。
connection-browser-note = 网页无法搜索网络上的打印机。请输入打印机网络设置中显示的地址。首次连接时，浏览器会询问是否允许此网页访问本地网络上的设备，请选择允许。
# PrusaLink is a protocol's name.
connection-prusa-in-browser = 网页无法通过 PrusaLink 发送文件。请使用桌面应用，或下载文件后用 U 盘传到打印机。
connection-speaks = 使用 { $theirs } 协议，而非 { $ours }
connection-not-found = 未在网络上找到
connection-not-looked = 尚未搜索
connection-take-off = 从此打印机配置的列表中移除
connection-looking = 正在搜索网络上的打印机
connection-all-listed = 找到的打印机均已列入列表。
connection-other-model = 型号与此配置不符
connection-add-all = 添加此型号的全部 { $count } 台打印机
connection-set-up-here = 在此窗口中设置
connection-forget-login = 忘记 { $host } 的登录信息
connection-set-up-another = 设置另一台
connection-login-note = 登录信息仅保存在此窗口的设置中，不会写入配置。
connection-password = 密码
connection-api-key = 或 API 密钥

## panels/printer_card.rs

card-open-printer = 打开打印机
card-search-failed = 无法通过任何网络发出搜索请求
card-nothing-answered = 地址 { $address } 无响应
card-destination-several = 此配置当前发送文件的目标打印机。点击可查看列表中的其他打印机或重新扫描
card-not-answering = 无响应
card-connecting = 正在连接
card-not-asked = 尚未查询
card-paused = 已暂停
card-ready = 就绪
card-stopped-error = 已停止：{ $error }
card-finished = 已完成
card-stopped = 已停止
card-last-print = 上次打印
card-layer-of = 第 { $layer } 层，共 { $count } 层
card-light-source = 光源
card-hood = 防护罩
card-celsius = { $name } { $value } °C
card-almost-done = 即将完成
card-minutes-left = 剩余 { $minutes } 分钟
card-hours-left = 剩余 { $hours } 小时
card-time-left = 剩余 { $hours } 小时 { $minutes } 分钟

## panels/slice.rs

slice-to = 切片为 .{ $extension }
slice-tooltip = 将打印平台上的内容栅格化，生成可打印文件
slice-send-tooltip = 将打印平台上的内容栅格化，并将文件发送到打印机
slice-all = 将全部 { $count } 个平台切片为 .{ $extension }
# Plates on printers writing different containers: each file takes its printer's own.
slice-all-files = 对全部 { $count } 个平台切片
# Each plate goes to the printer on the network it prints on.
slice-send-all = 发送全部 { $count } 个平台…
# The Send plates sheet: where each plate goes before Send all starts.
send-plates-title = 发送平台
# A plate's row: its name and how many models it holds.
send-plates-plate = { $name } · { $count } 个模型
# The resin box of a plate whose printer has no resin set up.
send-plates-no-resin = 选择树脂
# The run picks the first machine of the plate's printer that no other plate takes.
send-plates-first-free = 首台空闲打印机
# A plate whose printer takes files only on a drive, not over the network.
send-plates-no-network = 不支持网络传输
send-plates-summary = 将 { $total } 个平台中的 { $count } 个发送到 { $printers } 台打印机
send-plates-send = 发送 { $count } 个平台
# The foot of the Send plates sheet while no plate has a printer to go to yet.
send-plates-count = 已选 { $count } 个平台，共 { $total } 个
# Why Send cannot start: every plate is switched off.
send-plates-none = 请启用至少一个平台以便发送
slice-every-tooltip = 所有含模型的平台：{ $count } 个
slice-send = 切片并发送
# The send primary once the plate as it stands is sliced: the file goes as it is, not sliced twice.
slice-send-sliced = 发送
slice-send-sliced-tooltip = 直接将切片文件发送到 { $name }，无需重新切片
slice-start-tooltip = 开始打印已发送到 { $name } 的文件
slice-start-print = 开始打印
slice-saved-instead = { $why }，将改为保存文件。
slice-cannot-send = 无法对整个层堆栈切片并发送
slice-slicing = 正在切片
slice-cannot-slice-into = 无法将切片文件写入 { $path }

## slicing.rs

slicing-cannot-read-profiles = 无法读取 { $dir } 中的配置
slicing-cannot-read-profiles-browser = 无法读取此浏览器中的配置
slicing-select-resin = 选择树脂
slicing-pick-machine = 请选择打印机，以确定切片所用的曝光屏。
slicing-add-resin = 请为此打印机添加树脂。曝光参数需在这台打印机上实测。
slicing-nothing-visible = 打印平台上没有可供切片的可见模型。
slicing-supports-growing = 仍在生成支撑。
# Why a run over every plate cannot start, naming the plate by its number in the plate bar.
slicing-plate-cannot = 平台 { $number }：{ $reason }
slicing-plate-no-printer = 平台 { $number } 未指定打印机
slicing-steps-by-header = 此打印机按文件头中指定的层厚移动打印平台。
slicing-one-for-the-stack = .{ $format } 文件在整个打印过程中只能使用同一组曝光参数和同一层厚，请移除曝光分区并关闭自适应层厚。
slicing-no-printer = 未加载打印机配置
slicing-no-resin = 未选择树脂，曝光参数需实测，无预设值
slicing-nothing-visible-error = 打印平台上没有可供切片的可见模型
slicing-supports-growing-error = 仍在生成支撑
slicing-no-format = 无法从 { $path } 确定切片文件格式
slicing-clipped = ，有 { $count } 层在曝光屏边缘被裁切
slicing-wrote = 已写入 { $path }：{ $layers } 层，{ $volume } ml，{ $weight } g{ $cost }{ $clipped }
slicing-cancelled = 已取消切片

## panels/destination.rs

slice-speaks-other = { $name } 使用 { $theirs } 协议，但此配置使用 { $ours } 协议发送。请在打印机设置中配置网络。

## hollow.rs

hollow-nothing-visible = 打印平台上没有可供抽壳的可见模型。
hollow-nothing-visible-error = 打印平台上没有可供抽壳的可见模型
hollow-done =
    { $count ->
        [0] 打印平台上没有可供抽壳的模型
       *[other] 已对 { $count } 个模型抽壳，节省 { $saved } ml 树脂
    }
hollow-cancelled = 已取消抽壳

## orient.rs

orient-nothing-visible = 打印平台上没有可调整朝向的可见模型。
orient-nothing-visible-error = 打印平台上没有可调整朝向的可见模型
orient-pose = 朝向 { $index } / { $count }
orient-stepped =
    { $count ->
        [0] 没有其他合适的朝向，请更改预设、支撑或抬升高度后重新搜索
       *[other] 已将 { $count } 个模型调整到下一个合适的朝向
    }
orient-turned =
    { $count ->
        [0] 所有模型均已处于最佳打印朝向
       *[other] 已调整 { $count } 个模型的朝向
    }
orient-seated = { $turned }，其中 { $count } 个直接放在打印平台上
orient-others = { $turned }，再次自动调整朝向可查看其他 { $count } 个合适的朝向
orient-supports-ml = 支撑用量 { $value } ml
orient-pull = 离型力 { $value } N
orient-tall = 高度 { $value } mm

## prepare.rs

prepare-nothing-visible = 打印平台上没有可进行打印准备的可见模型。
prepare-busy = 请等待平台上的当前任务完成。
prepare-running-why = 请等待打印准备结束。
prepare-step-orient = 正在调整朝向
prepare-step-repair = 正在修复
prepare-step-hollow = 正在抽壳
prepare-step-drain = 正在查找排液孔位置
prepare-step-supports = 正在放置支撑
prepare-step-cavity = 正在空腔内放置支撑
prepare-step-scan = 正在检查排液情况
prepare-step-check = 正在逐层检查
prepare-step-arrange = 正在排列平台上的模型
prepare-step-save = 正在保存文件
prepare-step-pause = 等待你操作
# What a paused run says when the recipe's pause gives no message of its own.
prepare-paused = 打印准备已暂停
prepare-check-unread = 无法逐层检查
prepare-save-no-printer-to-send = 没有可接收文件的打印机
prepare-cancelled = 已取消打印准备，平台已恢复原状
prepare-ended = 打印准备已停止，已保留此前的更改
prepare-gate-held = 方案在此步骤停止
prepare-step-cannot-run-yet = 此处暂不支持“{ $step }”步骤
prepare-done = 已为 { $count } 个模型完成打印准备

## prepare/recipes.rs

prepare-recipe-missing = 找不到方案 { $recipe }
# The window's line over the recipe's own error, which stays in English.
prepare-recipe-cannot-run = 无法运行方案 { $recipe }
# The kind of a recipe's step, a noun naming what the step does.
recipe-kind-repair = 修复
recipe-kind-orient = 调整朝向
recipe-kind-hollow = 抽壳
recipe-kind-drain = 排液孔
recipe-kind-supports = 支撑
recipe-kind-check = 检查
recipe-kind-arrange = 排列
recipe-kind-save = 保存
# A step that ends the run when its condition holds.
recipe-kind-gate = 停止条件
recipe-kind-pause = 暂停

## relief.rs

relief-nothing-visible = 打印平台上没有可压印纹理的可见模型。
relief-no-textures = 这些模型都不含纹理。请选择一张图片平铺到模型上，或打开同目录下带有纹理图片的 OBJ 文件或内嵌纹理图片的 3MF 文件。
relief-nothing-to-press = 打印平台上没有带可压印纹理的模型
relief-done = 已在 { $count } 个模型上压印深度为 { $depth } mm 的浮雕
relief-done-coarsened = 已在 { $count } 个模型上压印深度为 { $depth } mm 的浮雕，其中 { $coarsened } 个使用的网格比指定精度要求的更粗
relief-picked-picture = 已选择 { $name } 作为压印图片

## panels/inspector/position.rs

position-global = 全局
position-local = 局部
position-move = 移动
position-move-reset = 移回打印平台中心
position-move-along = 沿 { $axis } 轴移动
position-rotation = 旋转
position-rotation-reset = 恢复模型导入时的朝向
position-rotation-about = 绕 { $axis } 轴旋转
position-scale = 缩放
position-scale-reset = 恢复模型导入时的大小
position-size = 尺寸
position-ratio = 比例
position-keep-proportions = 保持比例
position-axis-size = { $axis } 轴尺寸
position-axis-ratio = { $axis } 轴比例
position-place = 放置
position-on-plate = 贴合平台
position-centre = 居中
position-scale-to-fit = 缩放至适合平台
position-lift = 抬离平台
position-click-face = 选择一个面
position-lay-on-face = 按面放置
position-auto-orient = 自动调整朝向
position-limit-tilt = 限制倾角
position-limit-tilt-note = 限制模型相对当前朝向的旋转角度。设为 0 时保持当前朝向。
position-max-tilt = 最大倾角
position-clean-surface = 表面光洁
position-clean-surface-about = 优先避免在外观面上放置支撑，再从符合条件的朝向中按预设择优。如果只需在外观面上增加少量接触点就能显著改善预设指标，也会同时列出该朝向供选择。未涂绘时，系统会根据模型形状，将朝外无遮挡、细节丰富的面识别为外观面。
position-paint-shown = 涂绘
position-paint-shown-clear = 清除
orient-looking = 正在评估各个朝向
orient-proving = 正在模拟打印，比较最佳候选朝向
orient-cancelled = 已取消自动调整朝向
orient-preset-supports = 支撑
orient-preset-peel = 离型
orient-preset-shortest = 时间
orient-preset-auto = 自动
orient-preset-supports-hint = 在所有朝向中选择支撑耗用树脂最少的朝向。
orient-preset-peel-only-hint = 使离型膜承受的离型力最小，不考虑吸盘效应和孤岛。
orient-preset-shortest-only-hint = 使层数最少，不考虑吸盘效应和孤岛。
orient-preset-auto-hint = 平衡支撑用量、离型力和打印时间，尽量兼顾各项指标。
position-mirror-across = 沿 { $axis } 轴镜像
position-mirror-copy = 创建镜像副本
position-place-about = “贴合平台”将模型放到打印平台上。“居中”将模型移到平台中心上方。“按面放置”将点击的面旋转至朝下并贴合平台。“镜像”可翻转所选模型，也可在模型旁放置镜像副本。

## panels/inspector/paint.rs

paint-brush = 画笔
paint-surface-angle = 表面角度
paint-inside = 内部
paint-hint-point = 点击放置，按住 Shift 点击可从上一点连线，按住 Alt 点击可移除。
paint-hint-point-touch = 轻触放置。在模型上方开启“连线”可从上一点连线，开启“移除”可移除点。
paint-hint-paint = 拖动涂绘，按住 Cmd-Shift 点击可涂绘整个表面，按住 Alt 可擦除。
paint-hint-paint-touch = 拖动涂绘。在模型上方开启“表面”可轻触涂绘整个表面，开启“擦除”可擦除涂绘内容。
paint-hint-block = 拖动标记禁放区，按住 Cmd-Shift 点击可标记整个表面，按住 Alt 可擦除。
paint-hint-block-touch = 拖动标记禁放区。在模型上方开启“表面”可轻触标记整个表面，开启“擦除”可擦除禁放区。
paint-hint-erase = 拖动擦除涂绘区和禁放区，按住 Cmd-Shift 点击可擦除整个表面。
paint-hint-erase-touch = 拖动擦除涂绘区和禁放区。在模型上方开启“表面”后，轻触即可清除整个表面的标记。
paint-fill-help = 填充区域的支撑分为沿边缘布置的外圈支撑和覆盖其余区域的内部支撑。偏移量决定各自向内缩进的距离，外圈从边缘算起，内部从外圈算起。对于大面积平面，可在第一圈内侧添加第二圈。内部支撑可按网格排列、沿外圈逐圈排列或随机分布。外圈和内部可分别使用独立配置，也可使用当前组。间距越小，支撑越密集、越牢固，留下的痕迹也越多。
paint-rim = 外圈
paint-line-spacing = 线间距
paint-offset = 偏移量
paint-second-rim = 第二圈
paint-second-rim-gap = 与第一圈的间距
paint-pattern-grid = 网格
paint-pattern-rings = 环形
paint-pattern-random = 随机
paint-profile = 配置
paint-profile-in-hand = 当前组
paint-fill = 填充涂绘区
paint-filled =
    { $count ->
        [0] 涂绘区内没有可放置支撑的位置
       *[other] 已在涂绘区内填充 { $count } 个支撑
    }
paint-clear-blocked = 清除禁放区
paint-clear-both = 清除涂绘区和禁放区
paint-clear-painted = 清除涂绘区
paint-dropped = 已移除 { $name } 和 { $count } 个支撑

## panels/inspector/drain.rs

drain-hole-size = 孔径
drain-trapped-resin = 残留树脂
drain-opening = 开口
drain-raft-opening-note = 点击模型或其底筏即可开孔，按住 Alt 点击已有的孔即可移除。无论模型是否已抽壳，放置后都会立即开孔。点击孔底可继续向内钻孔。点击时会穿过支撑，不会切到支撑。
drain-raft-opening-note-touch = 轻触模型或其底筏即可开孔。要移除孔，请在模型上方开启“移除”后轻触该孔。无论模型是否已抽壳，放置后都会立即开孔。轻触孔底可继续向内钻孔。轻触时会穿过支撑，不会切到支撑。
drain-fact = { $count } 处残留
drain-fact-unchecked = 未检查
drain-dig = 开挖通道（{ $count } 个点）
drain-dig-tooltip = 在各点下方开挖与孔径相同的管状通道，仅两端开口。
drain-dug = 已开挖 { $count } 条通道
drain-check-again = 重新检查
drain-check = 检查排液
drain-check-tooltip = 对平台上的模型逐层剖切并追踪空气流通路径，查找无法排出的树脂。
drain-cancelled = 已取消排液检查
# A word in the tight companion button beside Check drainage: drills the holes found for you.
drain-auto = 自动
drain-auto-tooltip = 为所选模型中每处残留树脂查找排液孔和排气孔的位置，复查确认能够排液后再钻孔。
drain-auto-looking = 正在查找排液孔位置
drain-hole = 孔
drain-channel = 通道
drain-channel-note = 每次点击模型都会添加一个点。通道沿所有点的下方延伸，与孔的宽度和轮廓一致，仅两端开口。
drain-sizes-note = 深度从表面向内测量。锥度小于 1 时，孔呈锥形。
drain-round = 圆形
drain-polygon = 多边形
drain-sides = 边数
drain-turn = 旋转角度
drain-polygon-note = 各顶点位于以孔径为直径的圆上，旋转角度以水平方向为基准。在侧壁开孔时，可旋转到一个顶点朝上的位置，使孔顶呈尖角，避免打印时下垂。
drain-plugs = 孔塞
drain-plugs-switch-note = 开启后，每次钻孔都会立即在打印平台上生成一个孔塞，放在模型旁。孔塞取自孔壁切下的部分，四周按设定的间隙缩小，外表面沿用模型的轮廓，塞入后与模型表面齐平。关闭后，新孔不再生成孔塞，平台上已有的孔塞会保留。
drain-plug-gap = 单侧间隙
drain-plug-drift = 树脂的公差补偿已关闭。为使打印后的间隙符合设定，孔塞设计尺寸每侧加宽 { $drift } mm。
drain-plug-name = { $name }（孔塞 { $index }）
drain-plugs-failed = 无法切出排液孔的孔塞。
drill-refused = { $name } 即使修复后仍无法识别为实体，因此采用近似方式开孔，可能会一并切除孔内的其他结构。
drain-plugs-closed = 有 { $count } 个孔未生成孔塞，因为单侧间隙已与孔口等宽。
drain-plugs-sampled = 有 { $count } 个孔塞只能近似贴合表面，因为模型即使修复后仍无法识别为实体。
drain-plugs-aside = 打印平台上空间不足，已将 { $count } 个孔塞放在平台右边缘外侧。
drain-none-cut = 尚未开孔或开挖通道。
drain-clear-cuts = 清除 { $count } 处切口
drain-nothing-trapped = 没有残留树脂，平台上所有模型中的树脂都能排出。
drain-not-checked = 尚未检查
drain-not-checked-why = 检查可找出树脂无法排出的空腔。
drain-held = 有 { $volume } ml 树脂无法排出
drain-held-note = 残留树脂会在内部固化，增加离型时需抬起的重量。X 光透视中每处残留区域都标为红色，每处都需单独开孔。
drain-holes-placed = 已放置 { $count } 个孔
drain-drill-each = 为每处残留区域钻孔
drain-lowest-point = 在每处残留区域的最低点钻孔。
drain-pocket = 残留区域 { $index }
drain-drill = 钻孔
drain-drill-tooltip = 在此残留区域的最低点钻孔

## updates.rs

update-error-fetch = 无法获取 { $url }
update-error-feed = 无法读取更新源
update-error-version = `{ $version }` 不是正式发布的版本号
update-error-foreign = 更新源指向本项目发布页以外的地址：{ $url }
update-error-signature = 下载的文件未使用 Encrust 发布密钥签名
update-error-signed = 签名对应的是 `{ $found }`，而非 `{ $expected }`
update-error-archive = 无法解压下载的压缩包
update-error-missing = 下载的压缩包中没有 `{ $name }`
update-error-replace = 无法替换 { $path }
update-error-package = 软件包管理器拒绝了新软件包：{ $said }
update-error-password = 系统未授予安装权限，请从发布页下载新软件包
update-error-cancelled = 下载已取消
update-error-store = Microsoft Store 无响应
update-no-build = 此版本没有适用于当前平台的安装包。
update-cannot-check = 无法检查更新
update-installed = 已安装 Encrust { $version }
update-close-others = 请关闭其他 Encrust 窗口和工具，然后重启应用。
update-cannot-install = 无法安装 Encrust { $version }
update-cannot-open-store = 无法打开 Microsoft Store

## updates/install.rs

update-dev-build = 请重新编译以更新开发版。
update-no-exe = 找不到当前运行的程序所在的位置。
update-by-store = 此版本通过 Microsoft Store 更新。
update-by-package = 请下载新软件包以更新此版本。
# macOS: the app was opened from a disk image or from Downloads, where it cannot be replaced.
update-move-app = 要更新 Encrust，请将其移至“应用程序”文件夹，再从那里打开。

## panels/settings/updates.rs

updates-by-store = Microsoft Store 会自动将此版本更新到最新版。
updates-store-link = 在 Microsoft Store 中查看 Encrust
updates-daily = 每天检查一次更新
updates-privacy = 每天向 GitHub 请求一次最新版本信息。请求仅包含当前版本号，GitHub 可以看到你的 IP 地址。只有在你选择更新后，才会下载或安装。
updates-check-now = 立即检查
updates-looking = 正在检查更新
updates-newest = 已是最新版本。
updates-installing = 正在下载并验证签名
updates-restart-now = 立即重启
updates-in-store = 在 Microsoft Store 中更新
updates-install = 下载并安装
updates-skip = 跳过此版本
updates-release-page = 发布页

## panels/start.rs

start-title = 新建打印平台
# The button in the page's corner, for the snow and the string of lights together.
start-decorations-off = 关闭装饰
start-decorations-on = 开启装饰
start-setup = { $machine } · { $resin } · { $layer } µm
start-zone = 打开模型或项目
start-drop-here = 将模型或项目拖放到此处
start-drop-formats = STL、OBJ、3MF、切片文件或 .encrust 项目
start-open-model = 打开模型
start-open-project = 打开项目
start-recent = 最近打开
start-test-prints = 测试打印
start-clear-recent = 清空列表
start-models = { $count } 个模型
start-nothing-recent = 暂无记录。打开过的模型和项目会显示在这里。
start-test-print = 测试打印
start-gone = { $path } 已不存在
# A test print's tile, before it is fetched.
start-download = 下载
# A test print's tile, while it is fetched and its size is not known yet.
start-downloading = 正在下载
# Why a fetched test print could not be put on disk; the reason follows in English.
start-download-write = 无法写入 { $path }
# A test print that could not be fetched, and why.
start-download-failed = { $name } 下载失败：{ $error }
start-project = 项目

## panels/unreadable_profiles.rs

notice-unreadable = 有 { $count } 个配置无法读取，已跳过
notice-unreadable-file = { $path }：{ $reason }
notice-reset-profiles = 恢复为内置配置
notice-delete-profiles = 删除这些配置

## panels/stage_notice.rs

notice-cutting-preview = 正在切片以生成预览
notice-finding-walk = 正在查找沿表面的最短路径
notice-exporting = 正在导出模型
# A project file being written; $name is its file name.
notice-saving-project = 正在保存 { $name }
notice-drain-reading = 正在读取模型以生成排液孔和孔塞
notice-drain-drilling = 正在钻孔
notice-drain-plugs = 正在切割 { $count } 个孔塞
notice-drain-stopped = 已停止。保留粗切的孔，新孔不生成孔塞。
# $step is one of the prepare-step messages: what the run is doing now.
notice-preparing = 打印准备：{ $step }
# Moves a paused Prepare for print on to its next step.
notice-prepare-continue = 继续
# Tries the failed step of a waiting Prepare for print again and goes on.
notice-prepare-retry = 重试
# Tooltip of the close square on a waiting Prepare for print's notice.
notice-prepare-end = 在此停止并保留平台现状
# A waiting run's notice. $number is the recipe's step it waits at, $why the reason it waits.
notice-prepare-waits-at = 第 { $number } 步：{ $why }
notice-broken-one = { $name } 已损坏
notice-broken-several = 此平台上有 { $count } 个模型已损坏
notice-repair = 修复
notice-repair-all = 全部修复
notice-keep-as-is = 保持原样
notice-no-printer-resin = 尚未设置打印机和树脂
notice-no-printer = 尚未设置打印机
notice-no-resin = 尚未为此打印机设置树脂
notice-no-resin-why = 切片需要曝光时间。
notice-no-printer-why = 切片需要打印机的曝光屏参数和成型尺寸。
notice-set-up = 设置
notice-put-away = 收起
# A file made in a browser on a tablet or a phone; $name is its file name.
notice-ready-one = { $name } 已就绪
notice-ready-several = { $count } 个文件已就绪
notice-ready-how = 保存或发送到其他应用
# Opens the system's share sheet.
notice-ready-share = 分享
# Beside Share: saves the file on the device through the browser.
notice-ready-download = 下载
notice-ready-put-away = 关闭且不保存
# A cut into parts was asked for, but some of its cuts would be made with no joint.
notice-cut-plain = 有 { $count } 处切割将不生成连接
# $cuts is the numbers of those cuts, as in the Cuts list: "2, 5".
notice-cut-plain-which = 切割编号 { $cuts }（共 { $count } 处）：请更改或关闭连接，或移动切割位置
# Makes the cut into parts though those cuts get no joint.
notice-cut-anyway = 仍然切割
# A slice was held back: what the browser lets Encrust use would not hold it.
notice-slice-short = 切片时可能耗尽内存
# Both are megabytes: what the slice takes, and what is left.
notice-slice-short-by = 约需 { $needs } MB，可用 { $free } MB
# Both of the above in one line, for a recipe's run that stops at it.
notice-slice-short-told = 切片时可能耗尽内存：约需 { $needs } MB，可用 { $free } MB
# Slices the plate though the memory may run out.
notice-slice-anyway = 仍然切片
# Over a copy of a plate Encrust kept while it was not saved, from a run that ended without closing.
notice-recover = 上次退出时未保存
notice-recover-when = { $when } 创建的副本
# The name of the project file the plate belonged to, and how long ago it was copied.
notice-recover-of = { $name }，{ $when } 创建的副本
notice-recover-restore = 恢复
notice-recover-discard = 丢弃副本
notice-recover-discard-again = 再次点击叉号即可丢弃

## project.rs

project-save-and-close = 保存并关闭
project-save-and-new = 保存并新建项目
project-close-without-saving = 不保存并关闭
project-new-without-saving = 不保存并新建项目
project-save-and-open = 保存并打开另一个项目
project-open-without-saving = 不保存并打开另一个项目
project-cannot-open = 无法打开项目 { $path }
project-opened-note = 已打开 { $path }。{ $note }
# $count is how many projects opened together with it were not opened.
projects-left-out = 每个窗口一次只能打开一个项目。已打开一个项目，另有 { $count } 个项目已跳过。
# $release is the version number of the newer Encrust, such as 0.12.0.
project-opened-newer = 项目 { $path } 由较新版本 Encrust { $release } 保存。已跳过当前版本无法识别的设置，保存时会提示你输入新名称。
# $release is the version number of the newer Encrust, such as 0.12.0.
project-save-newer = 项目 { $path } 由较新版本 Encrust { $release } 保存，无法覆盖。请为打印平台选择新名称。
project-cannot-draw = 无法绘制项目预览图
project-cannot-write = 无法写入项目 { $path }
project-write-lost = 项目写入线程在完成前已停止
project-unsaved = 此打印平台有尚未保存到项目文件的更改。
project-recovered = 已从 Encrust 最近创建的副本恢复打印平台，尚未保存。
# $names lists support groups, comma separated. "Update to the saved profile" is the menu item under Save.
project-supports-behind = 此项目保存后，以下支撑组的配置已更新：{ $names }。请在“保存”下选择“更新为已保存的配置”以同步更改。
project-keep-working = 继续编辑

## project/state.rs

project-missing-printer = 未找到项目指定的打印机 { $printer }，已保留当前打印机
project-missing-resin = 未找到项目指定的树脂 { $resin }，已保留当前树脂
project-missing-both = 未找到项目指定的打印机 { $printer } 和树脂 { $resin }，已保留当前打印机和树脂

## autosave.rs

autosave-cannot-write = 无法为未保存的打印平台创建副本：{ $reason }

## panels/section.rs

view-model = 模型
view-side-by-side = 并排显示模型和切片层
view-mask = 层掩膜
section-pause = 暂停
section-of = 共 { $count } 层
section-no-layers = 无切片层
section-no-layers-yet = 暂无切片层
section-height-of = { $height } / { $top } mm
section-type-layer = 输入要跳转到的层号
section-layer-field = 第 { $layer } 层，输入层号即可跳转
section-go-to-issue = 第 { $layer } 层：{ $issue }，点击跳转
section-slider = 层号，共 { $count } 层
section-nothing-to-cut = 平台上暂无可剖切的模型
section-layers-range = 第 { $first } 至 { $layer } 层

## panels/settings/confirm.rs

confirm-cannot-undo = 此操作无法撤销。
confirm-click-again = 再按一次即可继续
confirm-asked-delete = 确定删除？
confirm-asked-take-off = 确定移除？
confirm-asked-stop = 确定停止？
confirm-machine-stays = 打印机会保留在打印机库中，可使用当前版本的内置参数重新添加。
confirm-untouched-resin = 从未为此树脂输入过任何参数，因此不会在树脂库中保留。
confirm-stays-in-pool = 此树脂会保留在树脂库中，可重新添加到此打印机或其他打印机。
confirm-stays-measured = 此树脂会保留在树脂库中，已在 { $printers } 上测量过。
confirm-comes-off = 也会从 { $printers } 上移除。
confirm-reset-unreadable = 重置无法读取的配置
confirm-delete-unreadable = 删除无法读取的配置
confirm-reset-named = 要丢弃你的 { $names } 副本并使用当前版本的内置配置吗？
confirm-reset = 重置
confirm-reset-own-gone = 以下自定义配置无法读取，也没有对应的内置配置，因此会一并删除：{ $names }。
confirm-delete-own-named = 要删除 { $names } 吗？这些自定义配置无法读取，也没有对应的内置配置。
confirm-delete = 删除

## panels/report.rs

report-what-happened = 实际发生了什么？你原本期望什么结果？
report-steps = 如何复现问题
report-title = 报告问题
report-stays-here = 此处不会发送任何内容，报告中也绝不会包含你的模型。
report-crashed = Encrust 上次因出错而关闭
report-crashed-why = 请在下方说明出错前的操作。报告中已包含错误信息。
report-include = 添加到报告
report-handed-why = 问题表单已在浏览器中打开。如果“Report from Encrust”字段为空，请将报告粘贴到该字段。
# The tooltip of Open an issue.
report-open-issue-tooltip = 在 GitHub 上打开已填入报告的问题表单，同时复制报告
report-include-profiles = 打印机和树脂配置
report-include-settings = 工具面板设置
report-include-plate = 平台上的模型数量
report-the-report = 报告内容
report-open-issue = 新建问题
report-copy = 复制报告
report-copied = 报告已复制到剪贴板
report-save = 另存为文件
report-cannot-write = 无法将报告写入 { $path }
report-cannot-hand-over = 无法传递报告

## sliced.rs

sliced-no-panel = 文件未注明曝光屏尺寸，也找不到曝光屏匹配的打印机。请先选择切片时使用的打印机
sliced-no-layers = { $name } 中没有切片层
sliced-layer-unreachable = { $name } 的第 { $layer } 层完全超出打印机的成型范围
sliced-cannot-decode = 无法解码 { $name } 的第 { $layer } 层
sliced-no-pixel = { $name } 中没有任何亮起的像素

## scene.rs

defect-open = 表面未闭合：有 { $count } 条边缺少另一侧的面
defect-degenerate = 有 { $count } 个面的面积为零
defect-duplicate = 有 { $count } 个重复面
note-folded = 有 { $count } 条边两侧的面折叠重合，将按原样切片
repaired-faces-removed = 已修复：已移除 { $count } 个退化面或重复面
repaired-flipped = 已修复：已纠正 { $count } 个面的朝向
repaired-inverted = 已修复：已将 { $count } 个壳体翻转为朝外
scene-plate-name = 打印平台 { $index }
scene-copy-numbered = { $name } 副本 { $count }
# The scope-* messages are what a tool works on, set into the tooltips of the Hollow,
# Supports and Relief buttons as their { $scope }.
scope-selected-one = 选中的模型
scope-selected = 选中的 { $count } 个模型
scope-plate-one = 平台上唯一的模型
scope-plate = 平台上的全部 { $count } 个模型

## panels/scene_panel.rs

models-broken = 已损坏
# A model standing into another model, or its supports into one.
models-meets = 相接
# The models it meets, by name, joined by commas.
models-meets-names = 与 { $names } 相接。点击跳转到相接处。
models-title = 模型
# Tooltip of the Models button in a narrow window; counts the models of every plate.
models-button = 项目中有 { $count } 个模型
# The button on a phone that opens the list of models; counts the models of every plate.
models-count = 模型 · { $count }
# Tooltip of the cross that closes that list on a phone; the models stay in the project.
models-close = 关闭模型列表
models-selected = 已选中 { $count } 个
models-picked = 已选 { $count } 个
models-project = · { $name }
models-arrange = 排列平台上的模型
models-duplicate = 复制 { $count } 个模型
models-array = 阵列
models-columns = 列数
models-rows = 行数
models-lay-out = 排列
models-show = 显示 { $name }
# The edit that made a model, one or two words after the file name in the model's row; keep it short.
models-step-lower = 下部
models-step-upper = 上部
models-step-dowel = 定位销 { $index }
models-step-part = 部件 { $index }
models-step-plug = 孔塞 { $index }
models-import-found = 导入时发现的问题

## samples.rs

sample-detail = 细节测试
sample-detail-about = 无支撑打印尖刺、三种角度的挑檐和标志的悬垂部分。
sample-exposure = 曝光检查
sample-exposure-about = 曝光不足时，细柱和薄片容易折断。曝光过度时，狭槽和小孔会封死。
sample-surface = 表面光洁度
sample-surface-about = 在圆顶和圆柱上观察像素锯齿和抗锯齿效果，在斜坡上观察层纹。
sample-fit = 配合量规
sample-fit-about = 销钉直径比 6 mm 的孔径小 0.3 mm 到大 0.1 mm 不等，越短的销钉越细。试试哪些能插入孔中。
sample-crustling = Crustling
sample-crustling-about = 项目吉祥物是一只宽 30 mm 的小石龟，龟壳上长着晶体。从它的爪子、棱角分明的晶面和布满凹坑的甲片，可以看出树脂和支撑能保留多精细的细节。首次点击时从项目仓库下载，约 9 MB。
# A test print that could not be made into a file to open; the reason follows in English.
sample-cannot-open = 无法打开 { $name }：{ $reason }

## job.rs

job-rasterising = 正在栅格化
job-thread-stopped = 切片线程在完成前已停止
job-cancelling = 正在取消
job-progress = { $stage }，第 { $done } 层，共 { $total } 层
job-working = { $stage }…

## job/pipeline.rs

job-cannot-start-threads = 无法启动切片线程
job-cannot-slice = 无法对模型进行切片
job-cannot-measure = 无法测量切片层组

## panels/inspector.rs

# Tooltip of the cross on a tool's card: closes the card and goes back to Select.
inspector-close = 关闭工具
inspector-about-select = 选中模型后，可移动、旋转、缩放、放平或镜像模型。
inspector-about-measure = 在模型上选择两个点或两个平面。
inspector-about-hollow = 在模型内部挖出空腔，节省树脂并减小离型力。
inspector-about-drain = 让树脂从抽壳后的模型中流出。
inspector-about-cut-tool = 沿平面或在模型上画出的线切割模型，也可将模型拆分为各个部件。
inspector-about-relief = 在模型表面压印纹理、添加文字，或将多个模型合为一体。
inspector-about-supports = 托住下方悬空的部分。
inspector-about-repair = 查看模型表面的问题，并通过封孔、翻转面或包裹模型来修复。
inspector-about-check = 查看打印时可能出现的问题及其所在层。
inspector-about-print-settings = 设置此平台的切片和曝光方式。初始值取自打印机和树脂设置，此处的更改仅对当前平台生效。打开或新建项目、添加平台或重启软件时，会重新读取这些设置。如需更改所有平台的初始值，请在“设置”中编辑打印机或树脂。

## web/files.rs

web-cannot-open-dialog = 无法打开文件对话框：{ $error }
web-cannot-hand-over = 无法传递 { $name }：{ $error }
web-cannot-keep = 浏览器无法暂存待发送的切片文件：{ $error }
web-cannot-read = 无法读取 { $name }：{ $error }
web-nothing-to-open = 所选文件均无法打开，请选择 .{ $extensions } 文件

## preview/picture.rs

preview-no-stack = 没有可预览的切片层组
preview-no-plate = 没有可预览的打印平台
preview-cannot-cut-under = 无法对当前预览层的下一层（下方）进行切片
preview-not-in-stack = 切片层组中没有第 { $index } 层
preview-cannot-rasterise = 无法栅格化 z = { $z } mm 处的层

## panels/printer_card/controls.rs

controls-stop-cost = 打印一旦停止就无法恢复。
controls-film = 离型膜已抬升 { $lifts } 次，上限 { $max } 次
controls-copy = 复制
controls-camera-off = 关闭摄像头
controls-rtsp = 视频流使用 RTSP 协议，请用支持该协议的播放器打开此地址。
controls-camera = 摄像头视频流

## import.rs

import-and-more = { $first }，另有 { $count } 项
import-cancelled = 已取消打开
import-no-extension = { $name } 没有文件扩展名
import-cannot-load = 无法加载 { $name }
import-no-vertices = { $name } 没有顶点

## repair.rs

repair-gone = { $name } 已不在打印平台上
repair-kept = 修复会给 { $name } 带来更多问题，已保留原样
repair-nothing = { $name } 已无需要修复的问题
repair-no-patch = { $name } 有 { $count } 处边界无法用补面封闭
repair-done = 已修复 { $name }：{ $what }
repair-done-open = 已修复 { $name }：{ $what }；仍有 { $count } 处边界无法封闭
repair-closed-holes = 已封闭 { $count } 个孔洞
repair-dropped-faces = 已删除 { $count } 个重复面
repair-stitched-seams = 已缝合 { $count } 处接缝
repair-dropped-shells = 已删除 { $count } 个无体积的碎片

repair-cancelled = 已取消修复
repair-failed = 无法修复 { $name }：{ $reason }
repair-turned-faces = 已翻转 { $count } 个面
repair-removed-supports = 已移除 { $count } 个支撑
# Supports shaped by hand that the mended surface stood in the way of, or took the footing of.
repair-regrew-supports = 已重新生成 { $count } 个手动编辑过的支撑
# After several models were repaired together, none losing a support but some regrowing one:
# $mended of the $total came out sound.
repair-several = 已修复 { $mended } 个模型，共 { $total } 个
# The same where $count supports were removed from the models in all.
repair-several-removed-supports = 已修复 { $mended } 个模型，共 { $total } 个，已移除 { $count } 个支撑
# $said is what was done or why it was not, as "Dropped 1 shell of Bust" or "Repair cancelled".
repair-and-removed-supports = { $said }；已移除 { $count } 个支撑
# $said as in the message before; the supports are those shaped by hand.
repair-and-regrew-supports = { $said }；已重新生成 { $count } 个手动编辑过的支撑
# Said beside a Repair button before it is pressed.
repair-may-remove-supports = 修复会移除失去附着面的支撑。
repair-wrapped = 已包裹成一个整体表面
repair-not-wrapped = 壳体无法精确求并集，未执行包裹

## panels/inspector/repair.rs

repair-mode-model = 模型：查找并修复问题
repair-mode-faces = 面：手动翻转、删除和桥接
repair-shells-title = 壳体
repair-shells-one = 请选择一个模型以列出其壳体。
repair-shells-note = 模型中每组相互连通的面构成一个壳体。点击列表项可选中壳体并将视图聚焦到它。点击眼睛图标可在列表打开期间隐藏该壳体，方便查看后方或内部。点击垃圾桶图标会立即删除该壳体。标题栏中的按钮可选中面积小于最大壳体面积百分之一的所有壳体，或反选壳体。
repair-listing = 正在列出壳体
repair-shell = 壳体 { $number }
repair-shell-faces = { $count } 个面
repair-shell-faces-open = { $count } 个面，未封闭
repair-drop-shell = 删除此壳体
repair-drop-shells = 删除 { $count } 个壳体
repair-pick-small = 选择小壳体
repair-pick-invert = 反选
repair-pick = 选择
repair-pick-faces = 面
repair-pick-edges = 边
repair-pick-faces-note = 在模型上拖动画笔选择面，按住 Alt 拖动可取消选择。同时按住 Cmd 和 Shift 可选取整片表面，直到相邻面的转角超过设定值。点击“翻转”可翻转所选面，点击“删除”可删除所选面。
repair-pick-faces-note-touch = 在模型上拖动画笔选择面。在模型上方启用“取消选择”可从选区中移除面，启用“表面”可选取整片表面，直到相邻面的转角超过设定值。点击“翻转”可翻转所选面，点击“删除”可删除所选面。
repair-pick-edges-note = 在孔洞轮廓上选择两条开放边，点击“桥接”可在两边之间补面，新面的顶点绕序与相邻面一致。选择第三条边时会取消选择第一条边。
repair-brush = 画笔
repair-brush-radius = 半径
repair-flood-angle = 表面转角
repair-picked = 已选择
repair-picked-model = 模型
repair-picked-faces = 面
repair-picked-edges = 开放边
repair-of-two = { $count } / 2
repair-nothing-picked = 尚未选择任何内容。
repair-no-edge-near = 指针附近没有开放边，请点击孔洞轮廓
repair-no-open-edges = 没有开放边，模型均已封闭，无需桥接
repair-finding-edges = 正在查找开放边
repair-clear-picks = 清空选择
repair-flip-faces = 翻转
repair-delete-faces = 删除
repair-bridge = 桥接
repair-pick-faces-first = 请先用画笔选择面。
repair-pick-two-edges = 请先选择两条开放边。
repair-editing = 正在修改面
edit-flipped = 已翻转 { $name } 的 { $count } 个面
edit-removed = 已删除 { $name } 的 { $count } 个面
edit-bridged = 已在 { $name } 上用 { $count } 个面完成桥接
edit-dropped-shells = 已删除 { $name } 的 { $count } 个壳体
edit-mended = 已对 { $name } 的面做了 { $count } 处修改
edit-no-such-face = { $name } 没有编号为 { $number } 的面，面从 0 开始编号
edit-no-such-shell = { $name } 没有编号为 { $number } 的壳体，壳体从 1 开始编号
edit-nothing-left = 已选中整个 { $name }，删除后模型将为空
edit-bridge-not-open = 其中一条边已不再是开放边，无法桥接
edit-bridge-same = 无法将一条边与其自身桥接
edit-bridge-in-line = 两条边在同一直线上，无法在其间生成面
job-thread-stopped-edit = 修改面的线程在完成前已停止
repair-found = 检查结果
repair-found-note = 显示导入时在所选模型中发现的问题。若未选择模型，则显示平台上所有模型的问题。点击一行可在模型上标出该类问题，并将视图聚焦到第一处。每次再点击都会跳到下一处，最后一处之后再点击即可隐藏标记。点击放大镜可统计相交面，大型模型可能需要较长时间。
repair-nothing-found = 没有需要修复的问题。
repair-count-crossings = 统计相交面
repair-nothing-on-plate = 打印平台上没有模型。
repair-holes = 孔洞
repair-open-edges = 开放边
repair-flat-faces = 零面积面
repair-doubled-faces = 重复面
repair-shells = 壳体
repair-crossing-faces = 相交面
repair-uncounted = –
repair-counting = …
repair-method = 方法
repair-method-repair = 修复
repair-method-close-holes = 封闭孔洞
repair-method-close-small-holes = 封闭小孔
repair-method-turn = 翻转面
repair-method-wrap = 包裹
repair-method-deep = 深度修复
repair-method-repair-note = 缝合接缝，删除重复面和无体积的碎片，封闭所有孔洞，并使补面朝外。如果修复会带来更多问题，则保留模型原样。
repair-method-close-holes-note = 仅封闭所有孔洞并使补面朝外。
repair-method-close-small-holes-note = 仅封闭因缺少单个面而形成的孔洞，不翻转任何面。
repair-method-turn-note = 翻转顶点绕序错误的面，使每个壳体的面都朝外，不添加新面。
repair-method-wrap-note = 先修复，再用一个完整的外表面包裹模型。重叠的壳体会精确合并，完全位于另一部件内部的部件会并入该部件。抽壳形成的空腔会保留。如果壳体因自相交等原因无法合并，则仅保留修复结果。
repair-method-deep-note = 如果其他方法未能修好模型，可先修复，再包裹，最后再次修复。与“包裹”一样，完全位于另一部件内部的部件会并入该部件。
repair-settings = 设置
repair-settings-note = 顶点与开放边的距离在接缝容差内时，会将该顶点缝合到边上。没有体积且面积小于最小碎片面积的壳体会被删除。
repair-seam-tolerance = 接缝容差
repair-smallest-shell = 最小碎片面积
repair-repair = 修复
repair-repairing = 正在修复

## panels/view_cube.rs

cube-top = 顶
cube-bottom = 底
cube-front = 前
cube-back = 后
cube-right = 右
cube-left = 左
# The button under the cube, and the action in the View menu, the key sheet and Find.
cube-home = 初始视图

## panels/mask_pane.rs

mask-pick-machine = 请选择打印机，以确定绘制各层图像所用的曝光屏。
mask-no-stack = 暂无可显示的切片层组。
mask-pixels = { $width } × { $height } px
zoom-out = 缩小
zoom-in = 放大
zoom-whole = 显示全图，也可双击
mask-cannot-draw = 无法绘制此层
mask-cannot-draw-full = 无法完整绘制此层

## network/errands.rs

errand-pausing = 正在暂停
errand-resuming = 正在恢复
errand-stopping = 正在停止
errand-camera-on = 正在开启摄像头
errand-camera-off = 正在关闭摄像头
errand-no-answer = 操作已结束，未收到响应

## app.rs

app-cannot-build-preview = 无法生成层预览

## job/hollow.rs

job-thread-stopped-hollowing = 抽壳线程在任务完成前已停止
hollow-no-room = 壁厚过大，模型内部没有足够空间形成空腔
job-hollow-stopping = 正在停止…
# The model of a plate being hollowed, then the step it is in.
job-hollow-model-step = 第 { $index } 个模型，共 { $total } 个：{ $step }
job-step-preparing = 正在检查模型
job-step-seeding = 正在测量表面
job-step-carrying = 正在构建距离场
job-step-refining = 正在细化距离场
job-step-surfacing = 正在构建表面
job-step-shaping = 正在收尾
job-step-reading = 正在读取模型
job-step-combining = 正在合并模型
job-step-finishing = 正在生成结果
job-step-mending = 正在修复网格
job-step-crossing = 正在查找自相交位置
job-step-searching = 正在寻找最佳摆放朝向
job-step-parting = 已完成 { $done } 次切割，共 { $total } 次
job-step-surveying = 正在分析模型形状
job-step-painting = 正在为模型涂色划分部件
job-hollow-preparing = 正在检查模型
job-hollow-seeding = 正在测量表面
job-hollow-carrying = 正在计算壁厚范围
job-hollow-refining = 正在细化壁面
job-hollow-surfacing = 正在构建内表面
job-hollow-shaping = 正在完成壳体构建

## job/import.rs

job-thread-stopped-import = 导入线程在任务完成前已停止
import-stage-reading = 正在读取
import-stage-repairing = 正在修复
import-stage-surfacing = 正在构建表面
import-stage-indexing = 正在建立索引
import-stage = { $stage } { $name }

## job/measure.rs

# Both are megabytes: what measuring the plate takes in a browser, and what is left.
job-measure-short = 内存不足，无法测量此打印平台上的模型。约需 { $needs } MB，当前可用 { $free } MB
job-thread-stopped-measuring = 测量线程在任务完成前已停止

## job/orient.rs

job-thread-stopped-orientation = 朝向调整线程在任务完成前已停止
job-orient-none = 未找到合适的朝向

## job/place.rs

job-thread-stopped-support = 支撑生成线程在任务完成前已停止
printer-printing-file = { $state }，{ $file }，{ $percent }%
job-cutting-plate = 正在为打印平台上的模型切片…

## job/preview.rs

job-thread-stopped-preview = 预览线程在任务完成前已停止

## job/relief.rs

job-thread-stopped-relief = 浮雕线程在任务完成前已停止
job-relief-no-texture = 有模型缺少可用于生成浮雕的纹理

## job/send.rs

job-thread-stopped-network = 网络线程在任务完成前已停止
job-send-starting = 正在启动 { $printer }
job-send-connecting = 正在连接到 { $printer }

## job/drains.rs

job-thread-stopped-drain-search = 排液孔搜索线程在任务完成前已停止

## job/trapped.rs

job-thread-stopped-drainage = 排液检查线程在任务完成前已停止

## job/repair.rs

job-thread-stopped-repair = 修复线程在任务完成前已停止

## arrange.rs

# A placing the core refused (Arrange, Duplicate, Array, a printer change, an import).
placing-no-footprint = 有模型在打印平台上的投影面积为零，无法确定摆放位置
arrange-nothing = 打印平台上没有可供排列的可见模型
# A placing the core refused, as above; the reason follows in English.
placing-failed = 无法摆放模型：{ $reason }
arrange-done = 已排列 { $count } 个模型
arrange-cleared = 已移开 { $count } 个模型以腾出空间
arrange-turned = 已旋转 { $count } 个模型以适应打印平台
arrange-short = 排列完成，平台上没有足够空间放置其余 { $count } 个模型

## drain.rs

drain-nothing-visible = 打印平台上没有可供检查的可见模型
drain-found =
    { $count ->
        [0] 无残留树脂，所有树脂均可排出
       *[other] 有 { $count } 处残留树脂
    }

## drain/auto.rs

drain-auto-cancelled = 已取消搜索排液孔位置
drain-auto-drilled =
    { $count ->
        [0] 未开孔
       *[other] 已开 { $count } 个孔
    }
drain-auto-trapped = 仍有 { $count } 处树脂无法排出，已用红色标出。
drain-auto-moved = 搜索期间有 { $count } 个模型发生变化，未对这些模型开孔。

## exchange.rs

exchange-cannot-import = 无法导入 { $path }
exchange-imported = 已导入 { $path }
exchange-choose-printer-file = 请先选择此文件切片时使用的打印机
exchange-choose-printer-resin = 请先选择此树脂配置对应的打印机

## export.rs

export-undrilled = 无法为 { $model } 开排液孔，已导出未开孔的模型。
# The reason follows in English.
export-failed = 无法导出模型：{ $reason }
export-lost = 模型写入线程在任务完成前已停止
export-stopped = 导出已停止，未写入任何内容。
# The name, without extension, a file of several models is offered under.
export-plate-name = 打印平台
filter-3mf = 3MF 模型
filter-stl = STL 模型

## panels/find.rs

find-group-tools = 工具
find-group-actions = 操作
find-group-models = 模型
find-move = 移动
find-open = 打开
find-nothing = 未找到匹配的名称

## panels/inspector/scope.rs

scope-keeping = 有 { $count } 个模型保留了各自的参数。

## panels/inspector/select.rs

select-selection = 选择
select-on-plate = 平台上共 { $count } 个
select-how = 点击选中模型。按住 Cmd 点击可加选模型，按住 Shift 点击可选中两者之间的所有模型。所有工具都将作用于选中的模型。
select-how-touch = 轻触选中模型。开启模型上方的“多选”后，轻触即可加选或取消选中模型。所有工具都将作用于选中的模型。

## panels/plate_strip.rs

plates-gather = 将所选模型移到此处
# Puts every plate of the project on the printer and resin of the plate right-clicked.
plates-share-machine = 将此平台的打印机和树脂应用到所有平台
plates-remove = 移除平台及其全部内容

## panels/printer_card/history.rs

history-none = 暂无打印记录。
history-read-again = 重新读取
history-at-layer-of = 第 { $layer } 层，共 { $total } 层
history-at-layer = 第 { $layer } 层
history-finished = 已完成（{ $when }）
history-stopped = 已停止（{ $at }，{ $when }）
history-failed = 打印失败（{ $at }，{ $when }）

## panels/printer_card/ring.rs

ring-printers = 网络中的打印机
ring-open = 打开此打印机

## panels/printer_card/sheet.rs

sheet-recent-prints = 最近的打印任务
sheet-firmware = 固件 { $version }

## panels/settings/machines/library.rs

library-all-brands = 所有品牌
library-import = 导入配置
library-custom = 自定义打印机
library-search = 搜索所有打印机
library-machines = { $count } 台打印机

## panels/stage.rs

stage-empty = 打印平台为空
stage-empty-how = 将模型拖入窗口
stage-open = 打开模型

## plate.rs

plate-select-printer = 选择打印机

## preview/job.rs

preview-nothing-visible = 打印平台上没有可供预览的可见模型
preview-cannot-cut = 无法对正在预览的层进行切片

## relief.rs

relief-no-pixels = 图像没有像素

## web/opfs.rs

web-no-storage = 此浏览器不支持私有文件存储

## job/reports.rs, in a browser

web-memory-ran-out = 浏览器内存已耗尽，当前任务已停止。请保存项目并重新加载页面后再继续。
web-thread-failed = Encrust 发生错误，当前任务已停止。请保存项目并重新加载页面后再继续。

## profiles.rs

picker-no-machine = 尚未添加打印机。请在“打印机和树脂”中添加。
picker-no-resin = 此打印机尚未添加树脂。请在“打印机和树脂”中添加。
picker-your-machines = 我的打印机
picker-machine-detail = { $maker } · .{ $extension }
picker-add-machine = 添加打印机
picker-on-machine = 用于 { $name }
picker-resin-detail = { $kind } · { $layer } µm
picker-add-resin = 添加树脂

hint-click = 点击
hint-drag = 拖动
hint-shift = Shift
hint-esc = Esc
hint-modifier-click = { $key } + 点击
hint-modifier-drag = { $key } + 拖动
hint-clear = 清除
hint-remove = 移除
hint-paint = 涂绘
hint-paint-shown = 涂绘外观面
hint-erase = 擦除
hint-measure-two-points = 两个点
hint-measure-second-point = 第二个点
hint-measure-two-faces = 两个平面
hint-measure-second-face = 第二个平面
hint-measure-freely = 自由测量
hint-drain-hole = 模型以开孔
hint-drain-channel = 模型以向通道添加点
hint-relief-write = 模型以在该处添加文字
hint-pick-without-writing = 仅选择，不添加文字
hint-supports-pick = 支撑的某个部分以选中它
hint-supports-carry = 移动所选部分
hint-supports-level = 沿平台水平移动
hint-supports-add = 加入选区
hint-supports-steps = 手柄，每次移动 1 mm
hint-hollow-solid = 模型以在该处保留实心结构
hint-hollow-rod = 从上一个实心区延伸出实心杆
hint-area-paint = 必须添加支撑的区域
hint-area-block = 禁止添加支撑的区域
hint-repair-faces = 要选择的面
hint-repair-edge = 开放边以选中它
hint-let-go = 取消选择
hint-supports-place = 模型以放置支撑
hint-supports-line = 放置一排支撑
hint-cut-part = 要标记的部件
hint-cut-through-point = 切割平面的下一个点
hint-cut-through-stop = 停止选点
hint-cut-parts-pick = 部件以选中它
hint-cut-parts-choose = 切割线或部件以选中它
hint-cut-parts-paint = 用所选部件涂色
hint-cut-parts-give = 将部件的面分给相邻部件
hint-gizmo-steps = 手柄，每次移动 1 mm 或旋转 15°
hint-enter = Enter
hint-backspace = Backspace
hint-cut-line-first = 模型以开始画线
hint-cut-line-next = 下一个点
hint-cut-line-freely = 在原位落点，不吸附
hint-cut-line-insert = 切割线以添加点
hint-cut-line-move = 点以移动它
hint-cut-line-remove = 点以移除它
hint-cut-line-close = 闭合切割线
hint-cut-line-take-back = 移除最后一个点
hint-cut-spot-add = 接缝以添加连接件
hint-cut-spot-move = 连接件以移动它
hint-cut-spot-remove = 连接件以移除它
# Where fingers work the window: stands where `hint-click` does, before the same texts.
hint-tap = 轻触
# Chips over the model, one or two short words each, as they share a phone's width. These stay on
# until tapped again and change what a tap or a drag does. A message naming one writes it as here.
touch-remove = 移除
touch-erase = 擦除
# The handles move in 1 mm and 15° steps.
touch-steps = 步进
# A tap adds to the selection.
touch-several = 多选
touch-rod = 实心杆
touch-line = 连线
# A dragged support is carried level, across the plate. Not the levelling of the printer.
touch-level = 水平移动
touch-freely = 不吸附
# A tap picks a model without writing text on it.
touch-pick = 仅选择
# The brush gives a part's faces to the parts next to it.
touch-give = 让出
# The brush takes faces off the pick.
touch-let-go = 取消选择
# A tap takes a whole surface.
touch-surface = 表面
# From here on the chips act once: start again, stop picking points, close the line, remove its last point.
touch-clear = 清除
touch-stop = 停止
touch-close-line = 闭合
touch-take-back = 撤回
# What a chip that stays on says while it is on: a whole sentence on a plate beside it.
touch-remove-blocker = 轻触实心区即可移除。
touch-remove-hole = 轻触孔即可移除。
touch-remove-support = 轻触支撑即可移除。
touch-remove-point = 轻触点即可移除。
touch-remove-fixing = 轻触连接件即可移除。
touch-erase-said = 在涂绘区域上拖动即可擦除。
touch-steps-said = 拖动手柄，每次移动 1 mm 或旋转 15°。
touch-steps-supports = 拖动手柄，每次将所选部分移动 1 mm。
touch-several-models = 轻触模型即可加选或取消选中。
touch-several-supports = 轻触支撑的某个部分即可加选或取消选中。
touch-rod-said = 轻触模型，从上一个实心区向此处延伸一根实心杆。
touch-line-said = 轻触模型，从上一个支撑到此处放置一排支撑。
touch-level-said = 拖动所选部分，使其沿平台水平移动。
touch-freely-said = 轻触即可在该处精确落点，不吸附。
touch-pick-said = 轻触仅选中模型，不添加文字。
touch-give-said = 在部件上拖动，将经过的面分给相邻部件。
touch-let-go-said = 在已选的面上拖动即可取消选择。
touch-whole-surface = 轻触即可选中整片表面。

## panels/send_file.rs

send-file-not-sliced = { $file } 不是 Encrust 可以发送的切片文件

## chat_extension.rs

chat-extension-fetching = 正在下载聊天客户端扩展…
chat-extension-opened = 已从 { $path } 打开聊天客户端扩展
# After the error, where the user can download it by hand.
chat-extension-failed = 无法打开聊天客户端扩展，请从 { $url } 下载。错误信息：{ $error }
chat-extension-write = 无法写入 { $path }
chat-extension-open = 无法打开 { $path }
