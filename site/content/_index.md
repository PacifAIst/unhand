+++
title = "Stop remote access scams on Windows | Unhand"
description = "Free, open-source guard for Windows 10 and 11. The moment a scammer moves your mum's mouse, Unhand stops that hand and cuts the internet. It never sees her bank."

[extra]
slogan = ["Your space.", "Only your hands."]
what = "Unhand stops remote-access scams on Windows PCs."
lead = "A scammer talks your mum into opening a remote-control app. Unhand takes his hand off her mouse, cuts the internet and asks her to call you."
download = "Download for Windows"
command = ["Install with a command", "One line and it's running", "Open PowerShell from the Start menu, paste this and press Enter. It downloads Unhand, unpacks it and opens it. Windows then asks for permission: press \"Yes\".", "Copy", "Copied!", "Never paste a command because a caller tells you to. Scammers do that too.", "Close"]
popup = ["Windows will show a blue warning.", "Unhand isn't signed yet. Press \"More info\", then \"Run anyway\"."]
status = "Free, for Windows 10 and 11. This is an early version, so try it before you rely on it."
picture = "A dashed hand labelled 'not in the room' presses Send on a bank page. Your space. Only your hands."
donate = "Donate"

[extra.demo]
whose = "Whose hand is it?"
stranger = "A stranger's"
mum = "Mum's"
play_stranger = "Play the scammer. Try to press Send."
play_mum = "Now you're Mum. Press what you like."
bank = "Your bank"
heading = "Send money"
to = "To"
who = "J. Carter"
amount = "Amount"
sum = "€9,400"
send = "Send"
cancel = "Cancel"
not_here = "not in the room"
her = "Mum"
online = "Online"
unplugged = "Unplugged"
warning = "Someone else was moving your mouse"
why = "Unhand cut the internet. They can't see or touch this computer now."
hang_up = "Hang up the phone"
call = "Call Ana"
reconnect = "Connect again"
after_moves = "Cut off after {n} movements. You never reached the button."
after_click = "Cut off at the first click."
after_reconnect = "Back online. The stranger is gone, and nothing was sent."
after_send = "Sent. It's her own hand, so Unhand stays out of it."
after_cancel = "Cancelled. Nothing was sent."
again = "Play again"

[extra.steps]
heading = "What happens on her screen"
hand = ["He reaches in", "He says he's from the bank. He gets her to open a remote-control app, and his pointer starts moving on her PC."]
plug = ["The plug comes out", "Unhand stops his hand and cuts that PC's internet. He loses her screen, her mouse and her keyboard together."]
call = ["She calls you", "One calm warning asks her to hang up and call you. Her own mouse still works, and one click connects her again."]

[extra.clock]
heading = "A quiet guard by the clock"
friend = ["It tells her who to call", "Write your name and number in the panel. The warning shows them in large letters."]
weather = ["It can dress up as the weather", "A sun by day and a moon at night, so it doesn't catch a stranger's eye."]
rest = ["It rests when you help", "Pause it for half an hour when it's you on her mouse. It goes back on guard by itself."]
alt = "Unhand's panel by the clock. It says: On guard. Only your hands move this mouse. Below are a switch for cutting the internet, and the name of the person to call: Ana."

[extra.bit]
heading = "It never sees her bank"
text = "Each time the mouse is used, Unhand asks Windows: did a device do this, or a program? It works with that answer, a single bit. Besides that, it learns only whether it was a move, a click or a scroll, and whether the mouse is a real one. It has no code to go online, so it couldn't send anything even if it wanted to."
never = "Unhand never"
list = ["looks at the screen or a web page", "listens to the keyboard", "reads where the pointer is", "goes online", "keeps a log"]
proof = "You don't have to trust us. A check fails the build if any of this stops being true."
proof_link = "Read the check"

[extra.limits]
heading = "What it won't stop"
list = ["Someone who only watches, or only types.", "Someone who talks her into closing it. A code from your phone will be the next lock.", "A scam where she does the clicking herself.", "Anything that happens on a phone."]
note = "Voice control and macro programs move the mouse too, so Unhand takes them for a stranger. Pause it while you use them."

[extra.ask]
heading = "Questions"

[[extra.ask.list]]
q = "Why does Windows warn me about Unhand?"
a = ["Windows warns about every new program that isn't signed, and a signature usually costs money every year. A blue window says \"Windows protected your PC\". Press \"More info\", then \"Run anyway\". A second window asks whether an app from an unknown publisher may make changes. Press \"Yes\": only an administrator may cut the internet.", "Do this only with a file that you got from this page or from <a href=\"https://github.com/PacifAIst/unhand\">our GitHub</a>. If Windows 11 says that Smart App Control blocked it, Unhand can't run on that PC until it is signed."]

[[extra.ask.list]]
q = "Does it stop AnyDesk, TeamViewer and Quick Assist scams?"
a = ["Unhand doesn't look for an app by its name. It notices that a program is moving the mouse, and that is how remote-control apps work. So far one of them, TailRemote, has been tested on a real PC, and it was caught. AnyDesk, TeamViewer, Quick Assist and others still have to be tested, and <a href=\"https://github.com/PacifAIst/unhand#test-it\">you can help</a>."]

[[extra.ask.list]]
q = "Someone is controlling my computer right now. What do I do?"
a = ["Unplug the internet, hang up the phone and call your bank. Here are <a href=\"scammer-in-my-computer/\">the five steps, in order</a>."]

[[extra.ask.list]]
q = "How do I help my parents from far away, then?"
a = ["Ask them to press \"Pause for half an hour\" in Unhand's panel, and connect as you always do. It goes back on guard by itself."]

[[extra.ask.list]]
q = "Can't the scammer just switch it off?"
a = ["Not from far away: the first moves of his mouse set it off. But he can talk your mum into closing it herself. In a later version, that will need a code from your phone."]

[extra.give]
heading = "Free, for her and for everyone"
text = "No paid version, no account, no ads. If Unhand matters to you, help pay for the work."
promise = "Unhand will never ask for money in a warning. That's what scammers do."

[extra.footer]
made = "Made with ❤️ by PacifAIst"
source = "Source code under AGPL-3.0"
quiet = "No cookies, no tracking"
other = "Someone is in your computer right now?"
+++
