# Codot · 面板图解与设计沿革

[使用指南](README.md) · [额度读取与刷新](implementation.md) · [Windows](windows.md) · [macOS](../macos/README.md)

## 2.0 预览中的两种读法

<p align="center">
  <a href="images/codot-macos.png"><img src="images/codot-macos.png" width="34%" alt="Mac 显示剩余额度"></a>
  <a href="images/codot-windows.png"><img src="images/codot-windows.png" width="63%" alt="Windows 显示已用额度"></a>
</p>

| 看哪里 | Mac 左图 | Windows 右图 |
| --- | --- | --- |
| 读数方向 | 顶部写着「剩余」 | 底部写着「已用」 |
| GPT 的 5 小时额度 | 还剩 79% | 已用 21% |
| 右侧时间 | 下一次重置，按本机时区显示 | 同样显示重置日期、星期和时间 |
| 来源与采样时间 | 每组进度条下方 | 每组下方，底部另列最早采样时间 |

**固定和排序互不影响。** 单击任务栏或菜单栏展开面板，点图钉切换常驻服务。拖动左侧手柄调整顺序。想停用常驻项，先固定另一个服务。

**看清 0% 和横线。** 右图 Antigravity 的 Claude/GPT 显示已用 0%，左图显示剩余 100%。两图右侧的横线表示没有重置时间。单独的 Claude 订阅显示在上一组。

**减少打扰。** 2.0 预览版取消了常驻图标的悬停额度提示。主动单击才展开详情。Windows 再次单击或按 Esc 即可收起。

## Windows 1.x 的任务栏设计

![原版一半大小、透明、居中](images/half-size-centered.png)

这个版本的重点是持续可见、少占位置、避免多余的标识与文案。两行合在一起和系统图标区域垂直居中。用户不需要打开窗口、点击托盘或切换到 Codex 才能知道额度。

## 调整过程

### 1. 原始任务栏组件

![初始大尺寸，含图标与重置文案](images/original.png)

上游的任务栏形式满足持续显示需求，但图标、黑色底板和尾部文字让组件显得较重。

### 2. 去图标、去尾部文字

![清理后的原尺寸](images/clean-full-size.png)

删除中间 GPT 图案，恢复时间从 `20:37重置`、`10/27重置` 改成 `20:37`、`10/27`。

### 3. 尝试三分之一尺寸与透明背景

![三分之一尺寸的尝试](images/one-third-transparent.png)

透明背景更容易融入任务栏，但宽高各 1/3 后文字太小；原来的底部定位还会使组件贴住屏幕边缘。

### 4. 最终选择一半大小、居中

改为宽高各 1/2，并将顶部坐标改为 `任务栏顶部 + (任务栏高度 - 组件高度) / 2`。保留透明背景。

截图按调整阶段保留，因此不同图片里的额度、时间和日期可能不同；它们不是固定演示数据。

## 1.x 源码改动索引

| 文件 | 修改内容 |
| --- | --- |
| `src/window.rs` | DPI 后半尺寸缩放、背景像素 alpha 为 0、任务栏垂直居中、缩短时间列的测量样本、中文与每分钟刷新默认值、默认细条与大字选项 |
| `src/provider_icons.rs` | 跳过 Codex provider 图案绘制，保留其他 provider 的上游逻辑 |
| `src/poller.rs` | 中文 5 小时/每周格式不再添加“重置”后缀，同步现有测试预期 |
| `Cargo.toml` / `Cargo.lock` | 独立版本 1.0.0、项目地址和产品说明 |
| `scripts/install.ps1` | 下载指向本仓库、默认配置开机启动、兼容缺少 PE 字符串版本的本地构建 |
| `scripts/package.ps1` / `scripts/install.cmd` | 可复现的发布打包和解压后双击安装入口 |
| `.github/workflows/release.yml` | Windows 测试、编译和 Release 产物打包 |

## Windows 1.x 的交互

左侧细线仍可横向拖动；悬停仍可查看用量更新时间和错误；右键仍可打开菜单。透明区域不会再遮住任务栏底色。半尺寸和透明样式是本定制版的固定外观，该版本没有单独的缩放选项。
