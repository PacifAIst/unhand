+++
title = "防远程控制诈骗，守护父母的电脑 | Unhand 松手"
description = "免费开源的 Windows 10 和 11 守护程序。骗子一动妈妈的鼠标，Unhand 就拦住那只手并切断网络，从不查看她的银行信息。"

[extra]
slogan = ["你的空间，", "只由你掌控。"]
what = "Unhand 在 Windows 电脑上<wbr>阻止远程控制诈骗。"
lead = "骗子哄妈妈打开远程控制软件。Unhand 会把那只手从她的鼠标上拿开，切断网络，并提醒她给你打电话。"
download = "下载 Windows 版"
command = ["用命令安装", "一行命令，马上运行", ["从“开始”菜单打开 PowerShell，粘贴这行命令，然后按回车键。", "如果 Windows 弹出警告，请点“更多信息”，再点“仍要运行”。请求许可时点“是”。", "可选：点击时钟旁的 Unhand，写上该打给谁。"], "复制", "已复制！", "不要因为电话里有人让你做，就粘贴任何命令。骗子也会这样做。", "关闭"]
popup = ["Windows 会弹出蓝色警告。", "Unhand 还没有签名。请点“更多信息”，再点“仍要运行”。"]
status = "免费，适用于 Windows 10 和 11。这是早期版本，请先试用，再依靠它。"
picture = "一只标着“不在这里”的虚线手正在银行页面上点击转账。你的空间，只由你掌控。"
donate = "捐赠"

[extra.demo]
whose = "这是谁的手？"
stranger = "陌生人"
mum = "妈妈"
play_stranger = "扮演骗子，试着点“确认转账”。"
play_mum = "现在你是妈妈，想点什么都可以。"
bank = "你的银行"
heading = "转账"
to = "收款人"
who = "李某某"
amount = "金额"
sum = "¥68,000"
send = "确认转账"
cancel = "取消"
not_here = "不在这里"
her = "妈妈"
online = "已联网"
unplugged = "已断网"
warning = "刚才有别人在动你的鼠标"
why = "Unhand 已切断网络。对方现在看不到，也碰不到这台电脑。"
hang_up = "挂断电话"
call = "打给小安"
reconnect = "重新联网"
after_moves = "移动了 {n} 下就被切断，你没能碰到按钮。"
after_click = "第一次点击就被切断。"
after_reconnect = "已重新联网。陌生人已经离开，一分钱也没转出去。"
after_send = "已转账。这是她自己的手，Unhand 不会干涉。"
after_cancel = "已取消，没有转出任何钱。"
again = "再试一次"

[extra.steps]
heading = "她的屏幕上会发生什么"
hand = ["他伸手进来", "对方自称是银行的人，哄她打开远程控制软件。他的光标开始在她的电脑上移动。"]
plug = ["网线弹开", "Unhand 拦住那只手，并切断这台电脑的网络。屏幕、鼠标和键盘，他一下子全都失去。"]
call = ["她打给你", "一条平静的提示请她挂断电话，再打给你。她自己的鼠标照常可用，点一下就能重新联网。"]

[extra.clock]
heading = "时钟旁的安静守护"
friend = ["告诉她该打给谁", "在面板里写上你的名字和电话，警告会用大字显示出来。"]
weather = ["可以扮成天气图标", "白天是太阳，晚上是月亮，不引起陌生人的注意。"]
rest = ["你来帮忙时，它会休息", "由你远程操作时，让它暂停半小时。时间一到，它会自己恢复守护。"]
alt = "时钟旁的 Unhand 面板，写着：正在守护，只有你的手能动这只鼠标。下面是切断网络的开关，还有该打给谁：小安。"

[extra.bit]
heading = "它从不看她的银行"
text = "每次使用鼠标时，Unhand 都会问 Windows：这是设备发出的，还是程序发出的？它依靠的就是这个答案，只有一个比特。除此之外，它只知道那是移动、点击还是滚动，以及鼠标是不是真的。它没有任何联网代码，就算想发送什么也做不到。"
never = "Unhand 从不"
list = ["查看屏幕或网页", "监听键盘", "读取光标的位置", "连接网络", "保存记录"]
proof = "你不必相信我们。只要上面任何一条不再成立，自动检查就会让构建失败。"
proof_link = "查看检查代码"

[extra.limits]
heading = "它拦不住什么"
list = ["只看不动，或者只打字的人。", "说服她关掉 Unhand 的人。下一把锁会是你手机上的数字码。", "由她自己动手点击的骗局。", "发生在手机上的事。"]
note = "语音控制和宏程序也会移动鼠标，Unhand 会把它们当成陌生人。使用它们时，请先暂停 Unhand。"

[extra.ask]
heading = "常见问题"

[[extra.ask.list]]
q = "为什么 Windows 会对 Unhand 发出警告？"
a = ["凡是没有签名的新程序，Windows 都会警告，而签名通常每年都要花钱。蓝色窗口会说“Windows 已保护你的电脑”，请点“更多信息”，再点“仍要运行”。接着会问是否允许来自未知发布者的应用进行更改，请点“是”，因为只有管理员才能切断网络。", "请只对从本页或<a href=\"https://github.com/PacifAIst/unhand\">我们的 GitHub</a> 下载的文件这样做。如果 Windows 11 提示被智能应用控制（Smart App Control）阻止，那么在 Unhand 有签名之前，它无法在那台电脑上运行。"]

[[extra.ask.list]]
q = "能防 AnyDesk、向日葵、ToDesk 这类软件的诈骗吗？"
a = ["Unhand 不靠名称识别软件。它发现的是有程序在移动鼠标，而远程控制软件正是这样工作的。目前在真实电脑上测试过一款，TailRemote，成功识破。AnyDesk、向日葵、ToDesk 等还没有测试，<a href=\"https://github.com/PacifAIst/unhand/blob/main/README.zh.md#测试\">欢迎你来帮忙</a>。"]

[[extra.ask.list]]
q = "现在就有人在控制我的电脑，怎么办？"
a = ["断开网络，挂断电话，再打给银行。请看<a href=\"scammer-in-my-computer/\">按顺序的五个步骤</a>。"]

[[extra.ask.list]]
q = "那我怎么远程帮助父母？"
a = ["请他们在 Unhand 的面板上点“暂停半小时”，你再像平常一样连接。时间一到，它会自己恢复守护。"]

[[extra.ask.list]]
q = "骗子不能直接把它关掉吗？"
a = ["远程做不到：他的鼠标刚动几下就会触发警报。但他可能说服妈妈自己关掉。以后的版本里，关闭将需要你手机上的数字码。"]

[extra.give]
heading = "免费，为她，也为所有人"
text = "没有付费版，没有账号，没有广告。如果 Unhand 对你有意义，请帮忙支持这份工作。"
promise = "Unhand 绝不会在提示里要钱。只有骗子才那样做。"

[extra.footer]
made = "由 PacifAIst 用 ❤️ 制作"
source = "源代码采用 AGPL-3.0 许可"
quiet = "没有 Cookie，没有跟踪"
other = "现在就有人在控制你的电脑？"
+++
