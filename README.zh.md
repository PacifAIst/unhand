<p align="right"><a href="README.md">English</a> | <a href="README.es.md">Español</a> | <b>简体中文</b></p>

<p align="center">
  <a href="https://unhand.space/zh/"><img src="assets/hero.zh.svg" width="880" alt="动画：一只标着“不在这里”的虚线手滑向银行页面的转账按钮。网线从墙上弹开，那只手随即消失。一条平静的提示请她挂断电话，再打给小安。她照做了，再用自己的手点一下，重新联网。"></a>
</p>

<h1 align="center">Unhand 松手</h1>

<p align="center">
  <strong>你的空间，只由你掌控。</strong><br>
  免费的 Windows 守护程序，阻止远程控制诈骗。
</p>

<p align="center"><a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/donate.zh.svg" height="56" alt="捐赠"></a></p>

<p align="center"><a href="https://www.youtube.com/watch?v=yRqmMXKcpOg"><b>▶&#xFE0E; 看 15 秒视频</b></a></p>

<p align="center"><a href="https://unhand.space/zh/">unhand.space</a>：扮演骗子，看看你能走多远</p>

有个男人打电话给你妈妈，自称是银行的人，哄她打开向日葵、ToDesk 或 AnyDesk 这样的远程控制软件“处理问题”。现在，他的手握着她的鼠标，她的积蓄就在屏幕上。

Unhand 会把那只手拿开。远程的手一动鼠标，它就拦住光标，并切断这台电脑的网络，对方会同时失去屏幕、鼠标和键盘。一条平静的提示请她挂断电话，再打给你。

<p align="center">
  <img src="assets/panel.zh.webp" width="250" alt="时钟旁的 Unhand 面板。正在守护：只有你的手能动这只鼠标。有切断网络的开关，还有该打给谁：小安。">
  <img src="assets/warning.zh.webp" width="560" alt="警告：刚才有别人在动你的鼠标。Unhand 已切断网络。一，挂断电话。二，打给小安。按钮上写着：重新联网。">
</p>

> [!IMPORTANT]
> 这是早期版本。目前在真实电脑上测试过一款远程工具，成功识破。请先[亲自测试](#测试)，再依靠它。

## 安装

**下载 [unhand.zip](https://github.com/PacifAIst/unhand/releases/latest/download/unhand.zip)**，解压后打开 `unhand.exe`。适用于 Windows 10 和 11。

> [!WARNING]
> **Windows 会警告你两次**。Unhand 还没有签名，所以 Windows 不认识它。
>
> 1. 蓝色窗口会说 **Windows 已保护你的电脑**。请点**更多信息**，再点**仍要运行**。
> 2. 第二个窗口会询问来自**未知发布者**的应用。请点**是**，因为只有管理员才能切断网络。
>
> 请只对从本页下载的文件这样做。运行 `gh attestation verify unhand.zip --repo PacifAIst/unhand` 可以证明你的文件是 GitHub 用这份源代码构建的。

如果 Windows 11 提示被**智能应用控制**（Smart App Control）阻止，那么在 Unhand 有签名之前，它无法在那台电脑上运行。

**用命令安装**：打开 PowerShell，粘贴下面这一行，然后按回车。它会下载 Unhand，放进你的程序文件夹并打开。

```powershell
$z="$env:TEMP\unhand.zip"; irm https://unhand.space/unhand.zip -OutFile $z; Expand-Archive $z "$env:LOCALAPPDATA\Programs" -Force; start "$env:LOCALAPPDATA\Programs\Unhand\unhand.exe"
```

如果 Windows 弹出警告，请按上面的步骤处理。之后你还可以点开时钟旁边的 Unhand，写上该打给谁。绝不要因为电话里的人要求就粘贴命令。

## 为什么需要它

2025 年，美国 60 岁及以上的人报告的[网络犯罪损失达 77.5 亿美元](https://www.housingwire.com/articles/fbi-seniors-cybercrime-2025/)，比前一年多 59%。冒充技术支持和客服是损失第二大的类型。

**如果正在发生**：断开电脑的网络，挂断电话，再拨打银行卡背面的客服电话。在中国大陆，可以[拨打 96110 咨询，或拨打 110 报警](https://m.thepaper.cn/newsDetail_forward_32779995)。请看[按顺序的五个步骤](https://unhand.space/zh/scammer-in-my-computer/)。

## 工作原理

如果鼠标事件[由程序而不是设备发出](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct)，Windows 会做上标记。远程的手总是以程序的方式到来，所以 Unhand 不需要知道是哪个程序。

```mermaid
flowchart LR
    A[鼠标动了] --> B{设备还是程序？}
    B -- 设备 --> C[不打扰她]
    B -- 程序 --> D[拦住那只手]
    D --> E[切断这台电脑的网络]
    E --> F[挂断电话，打给小安]
```

- **虚假鼠标也会被发现**：有些工具会安装自己的鼠标驱动来躲开标记。Unhand 会检查每只鼠标是否连着真实的硬件。
- **滚轮和侧键不会触发它**：很多鼠标自带的程序会替它们滚动和点击。只要她的手还在鼠标上，Unhand 就不会干涉。
- **始终由她做主**：她自己的鼠标照常可用，点一下就能重新联网。对方再来，就再切断一次。

## 时钟旁的面板

- **该打给谁**：写上你的名字和电话，警告会用大字显示。
- **切断网络**：如果关掉这一项，Unhand 仍会拦住那只手，并显示警告。
- **暂停半小时**：由你远程帮忙时使用。时间一到，它会自己恢复守护。
- **时钟旁的图标**：可以扮成天气，白天是太阳，晚上是月亮。改变的只有图标和它的提示文字，在 Windows 的程序列表里，它仍然叫 Unhand。
- **随 Windows 启动**：Unhand 会在 `Program Files` 里放一份自己的副本，那里只有管理员才能改动。

## 测试

1. 请坐在这台电脑前，因为你的远程连接也会被切断。
2. 打开 Unhand，用远程工具从另一台设备连接，并在那边移动鼠标。
3. 警告应该会出现。点击**重新联网**，然后[告诉我们结果](../../issues/new?template=test-result.yml)。

| 远程工具 | 结果 |
|---|---|
| TailRemote | 已识破 |
| AnyDesk | 尚未测试 |
| TeamViewer | 尚未测试 |
| RustDesk | 尚未测试 |
| UltraViewer | 尚未测试 |
| 快速助手（Quick Assist） | 尚未测试 |
| ScreenConnect | 尚未测试 |
| ToDesk | 尚未测试 |
| 向日葵（Sunlogin） | 尚未测试 |
| UU远程 | 尚未测试 |

每次改动之后，GitHub 上的一台 Windows 电脑都会对成品演练一次骗局：由程序移动鼠标，网络必须断开，然后恢复。这就是[演练代码](xtask/src/rehearse.rs)。

## 零数据

| Unhand 从不 | 如何验证 |
|---|---|
| 连接网络 | 程序里只要出现[这些网络函数](xtask/src/zero_data.rs)中的任何一个，`cargo xtask zero-data` 就会报错 |
| 监听键盘或查看屏幕 | 同一项检查 |
| 读取光标的位置 | 同一项检查，也可以直接阅读监测鼠标的[代码](crates/unhand-eye/src)，不到 500 行 |
| 保存记录 | 同一项检查。它只保存你的设置，位于注册表 `HKCU\Software\Unhand` |

它只知道每个鼠标事件来自设备还是程序，是移动、点击还是滚动，以及那只鼠标是不是真的。仅此而已。

“捐赠”按钮会在你自己的浏览器里打开网页。Unhand 本身没有任何联网代码。

## 它拦不住什么

- 只看不动，或者只打字、不碰鼠标的人。
- 说服她暂停或关闭 Unhand 的人。下一把锁会是你手机上的六位数字码。
- 由她自己动手点击的骗局。
- 发生在手机上的事。

语音控制、宏，以及让两台电脑共用一只鼠标的程序也会移动鼠标，所以看起来像陌生人。使用它们时，请先暂停 Unhand。

## 内部结构

| 部分 | 作用 |
|---|---|
| [`unhand-core`](crates/unhand-core) | 所有判断，不含任何 Windows 代码 |
| [`unhand-eye`](crates/unhand-eye) | 询问 Windows 每个鼠标事件由谁发出，以及那只鼠标是不是真的 |
| [`unhand-gate`](crates/unhand-gate) | 用 Windows 自带的过滤器切断网络，再恢复 |
| [`unhand-look`](crates/unhand-look) | 绘制你看到的一切 |
| [`unhand`](crates/unhand) | 把它们组合起来，放在时钟旁 |
| [`unhand-demo`](crates/unhand-demo) | 在浏览器中运行的 `unhand-core`，供网站使用 |
| [`xtask`](xtask) | 零数据检查、下载包和网站 |

```sh
cargo test --workspace

# 生成下载包
cargo xtask package

# 像远程工具那样移动你的鼠标
cargo run --package unhand-eye --example stranger

# 保存每个窗口的图片
cargo run --package unhand-look --example gallery
```

接下来是：手机上的数字码、让已知远程工具无法联网的公开名单、与语音控制和平共处，以及带签名的下载包。

## 支持 Unhand

没有付费版，没有账号，没有广告。如果它对你有意义，请[帮忙支持这份工作](https://whydonate.com/fundraising/support-100-free-open-source-github-repositories)。Unhand 绝不会在提示里要钱，因为只有骗子才那样做。

## 许可证

[AGPL-3.0](LICENSE)。守护父母电脑的程序，应该对每一个想检查它的人开放，每一份修改过的副本也一样。[字体](crates/unhand-look/fonts)采用 SIL Open Font License。

---

<p align="center">
  由 PacifAIst 用 ❤️ 制作<br><br>
  <a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/button.png" alt="捐赠" height="84"></a>
</p>
