<p align="right"><b>English</b> | <a href="README.es.md">Español</a> | <a href="README.zh.md">简体中文</a></p>

<p align="center">
  <a href="https://unhand.space"><img src="assets/hero.en.svg" width="880" alt="Animation: a dashed hand labelled 'not in the room' slides towards the Send button on a bank page. The network plug jumps out of the wall and the hand is gone. A calm warning asks her to hang up and call Ana. She does, and one click of her own hand connects her again."></a>
</p>

<h1 align="center">Unhand</h1>

<p align="center">
  <strong>Your space. Only your hands.</strong><br>
  A free guard for Windows that stops remote-access scams.
</p>

<p align="center"><a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/donate.en.svg" height="56" alt="Donate"></a></p>

<p align="center"><a href="https://www.youtube.com/watch?v=yRqmMXKcpOg"><b>▶&#xFE0E; Watch it in 15 seconds</b></a></p>

<p align="center"><a href="https://unhand.space">unhand.space</a>: play the scammer and see how far you get</p>

A man phones your mum. He says he's from her bank, and he gets her to open a remote-control app such as AnyDesk or TeamViewer "to fix it". Now his hand is on her mouse and her savings are on the screen.

Unhand takes that hand off. The moment a remote hand moves the mouse, it stops the pointer and cuts that PC's internet, so he loses her screen, her mouse and her keyboard together. One calm warning asks her to hang up and call you.

<p align="center">
  <img src="assets/panel.en.webp" width="250" alt="Unhand's panel by the clock. On guard: only your hands move this mouse. A switch to cut the internet, and who to call: Ana.">
  <img src="assets/warning.en.webp" width="560" alt="The warning. Someone else was moving your mouse. Unhand cut the internet. One, hang up the phone. Two, call Ana. A button says: Connect again.">
</p>

> [!IMPORTANT]
> This is an early version. One remote tool has been tested on a real PC so far, and it was caught. [Try it yourself](#test-it) before you rely on it.

## Install

**Download [unhand.zip](https://github.com/PacifAIst/unhand/releases/latest/download/unhand.zip)**, extract it and open `unhand.exe`. It runs on Windows 10 and 11.

> [!WARNING]
> **Windows will warn you twice.** Unhand isn't signed yet, so Windows doesn't know it.
>
> 1. A blue window says **Windows protected your PC**. Press **More info**, then **Run anyway**.
> 2. A second window asks about an app from an **unknown publisher**. Press **Yes**, because only an administrator may cut the internet.
>
> Do this only with a file from this page. `gh attestation verify unhand.zip --repo PacifAIst/unhand` proves that GitHub built yours from this source.

If Windows 11 says that **Smart App Control** blocked it, Unhand can't run on that PC until it is signed.

**With a command.** Open PowerShell, paste this line and press Enter. It downloads Unhand, puts it in your programs folder and opens it:

```powershell
$z="$env:TEMP\unhand.zip"; irm https://unhand.space/unhand.zip -OutFile $z; Expand-Archive $z "$env:LOCALAPPDATA\Programs" -Force; start "$env:LOCALAPPDATA\Programs\Unhand\unhand.exe"
```

If Windows warns you, answer as above. Then, if you like, open Unhand by the clock and write who to call. Never paste a command because a caller tells you to.

## Why it's needed

Americans aged 60 and over reported losing [$7.75 billion to online crime in 2025](https://www.housingwire.com/articles/fbi-seniors-cybercrime-2025/), 59% more than the year before. Fake tech and customer support was the second most costly kind.

**If it's happening right now:** switch off the computer's internet, hang up, and call the bank on the number printed on the card. [All five steps, in order](https://unhand.space/scammer-in-my-computer/)

## How it works

Windows marks mouse events that were [sent by a program instead of a device](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct). A remote hand arrives as a program, so Unhand doesn't need to know which one.

```mermaid
flowchart LR
    A[The mouse moves] --> B{Device or program?}
    B -- Device --> C[Leave her alone]
    B -- Program --> D[Stop that hand]
    D --> E[Cut this PC's internet]
    E --> F[Hang up, call Ana]
```

- **Fake mice are noticed too.** Some tools install a mouse driver of their own to avoid the mark. Unhand checks that each mouse hangs from real hardware.
- **Scroll wheels and side buttons don't set it off.** The programs that come with many mice scroll and click for them. Unhand leaves those alone while her hand is on the mouse.
- **She stays in charge.** Her own mouse keeps working, and one click connects her again. If he comes back, he's cut off again.

## The panel by the clock

- **Who to call:** your name and number. The warning shows them in large letters.
- **Cut the internet:** if you switch this off, Unhand still stops the hand and shows the warning.
- **Pause for half an hour:** for when it's you helping from afar. It goes back on guard by itself.
- **Icon by the clock:** it can dress up as the weather, a sun by day and a moon at night. Only the icon and its label change. Windows still lists the program as Unhand.
- **Start with Windows:** Unhand puts a copy of itself into `Program Files`, where only an administrator can change it.

## Test it

1. Sit at the PC itself, because your remote session will end too.
2. Open Unhand, connect with a remote tool from another device and move the mouse from there.
3. The warning should appear. Press **Connect again**, and [tell us how it went](../../issues/new?template=test-result.yml).

| Remote tool | Result |
|---|---|
| TailRemote | Caught |
| AnyDesk | Caught |
| TeamViewer | Caught |
| RustDesk | Caught |
| UltraViewer | Caught |
| Quick Assist | Caught |
| ScreenConnect | Caught |
| ToDesk | Caught |
| Sunlogin (向日葵) | Caught |
| UU Remote (UU远程) | Caught |

After every change, a Windows machine at GitHub plays the scam against the finished program: a program moves the mouse, and the internet has to go and come back. This is [the rehearsal](xtask/src/rehearse.rs).

## Zero data

| Unhand never | How you can check |
|---|---|
| Goes online | `cargo xtask zero-data` fails if the program contains any of [these network functions](xtask/src/zero_data.rs) |
| Listens to the keyboard or looks at the screen | The same check |
| Reads where the pointer is | The same check, or read [the code](crates/unhand-eye/src) that watches the mouse, under 500 lines |
| Keeps a log | The same check. Only your settings are saved, in the registry under `HKCU\Software\Unhand` |

It learns whether each mouse event came from a device or a program, whether it was a move, a click or a scroll, and whether that mouse is real. Nothing else.

The Donate button opens a page in your own browser. Unhand itself has no code to go online.

## What it won't stop

- Someone who only watches, or only types, without touching the mouse.
- Someone who talks her into pausing or closing it. A six-digit code from your phone will be the next lock.
- A scam where she does the clicking herself.
- Anything that happens on a phone.

Voice control, macros and programs that share one mouse between two PCs move the mouse too, so they look like a stranger. Pause Unhand while you use them.

## Look inside

| Part | What it does |
|---|---|
| [`unhand-core`](crates/unhand-core) | Every decision, with no Windows code |
| [`unhand-eye`](crates/unhand-eye) | Asks Windows who sent each mouse event, and whether that mouse is real |
| [`unhand-gate`](crates/unhand-gate) | Cuts the network with Windows' own filter, and gives it back |
| [`unhand-look`](crates/unhand-look) | Draws everything you see |
| [`unhand`](crates/unhand) | Puts it together, beside the clock |
| [`unhand-demo`](crates/unhand-demo) | `unhand-core` in the browser, for the website |
| [`xtask`](xtask) | The zero-data check, the download and the website |

```sh
cargo test --workspace

# Makes the download
cargo xtask package

# Moves your mouse the way a remote tool does
cargo run --package unhand-eye --example stranger

# Saves a picture of every window
cargo run --package unhand-look --example gallery
```

Next come the code from your phone, a public list that keeps known remote tools offline, peace with voice control, and a signed download.

## Support Unhand

No paid version, no account, no ads. If it matters to you, [help pay for the work](https://whydonate.com/fundraising/support-100-free-open-source-github-repositories). Unhand will never ask for money in a warning, because that's what scammers do.

## License

[AGPL-3.0](LICENSE). A program that guards your parents' computer should be open to anyone who wants to check it, and so should every modified copy. The [fonts](crates/unhand-look/fonts) come under the SIL Open Font License.

---

<p align="center">
  Made with ❤️ by PacifAIst<br><br>
  <a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/button.png" alt="Donate" height="84"></a>
</p>
