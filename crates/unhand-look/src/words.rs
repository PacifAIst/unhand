//! Everything Unhand says, in English, Spanish and Chinese.

/// A language that Unhand speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English.
    #[default]
    English,
    /// Spanish.
    Spanish,
    /// Simplified Chinese.
    Chinese,
}

impl Language {
    /// Every language, in the order they are offered.
    pub const ALL: [Self; 3] = [Self::English, Self::Spanish, Self::Chinese];

    /// The best match for a tag such as `es-ES`.
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        match tag.split(['-', '_']).next() {
            Some("es") => Self::Spanish,
            Some("zh") => Self::Chinese,
            _ => Self::English,
        }
    }

    /// The short tag of this language.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::Chinese => "zh",
        }
    }

    /// Its name, in itself.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::Chinese => "中文",
        }
    }

    pub(crate) const fn words(self) -> &'static Words {
        match self {
            Self::English => &ENGLISH,
            Self::Spanish => &SPANISH,
            Self::Chinese => &CHINESE,
        }
    }

    /// What the icon by the clock says when the mouse rests on it.
    #[must_use]
    pub const fn tip(self, disguised: bool) -> &'static str {
        let words = self.words();
        if disguised { words.weather } else { words.tip }
    }

    /// Why Unhand doesn't start while somebody uses the PC from far away.
    #[must_use]
    pub const fn not_over_remote_desktop(self) -> &'static str {
        self.words().remote_desktop
    }
}

/// One language. `{}` stands for a time or a name.
pub struct Words {
    pub on: &'static str,
    pub on_more: &'static str,
    pub resting: &'static str,
    pub resting_more: &'static str,
    pub rest: &'static str,
    pub wake: &'static str,
    pub when: &'static str,
    pub cut_switch: &'static str,
    pub settings: &'static str,
    pub icon: &'static str,
    pub weather: &'static str,
    pub friend: &'static str,
    pub friend_hint: &'static str,
    pub startup: &'static str,
    pub preview: &'static str,
    pub donate: &'static str,
    pub off: &'static str,
    pub title: &'static str,
    pub cut: &'static str,
    pub not_cut: &'static str,
    pub stopped: &'static str,
    pub only_preview: &'static str,
    pub hang_up: &'static str,
    call: &'static str,
    call_someone: &'static str,
    pub reconnect: &'static str,
    pub reconnect_hint: &'static str,
    pub close: &'static str,
    tip: &'static str,
    remote_desktop: &'static str,
}

impl Words {
    pub fn call(&self, friend: &str) -> String {
        match friend.trim() {
            "" => self.call_someone.to_owned(),
            friend => self.call.replace("{}", friend),
        }
    }
}

const ENGLISH: Words = Words {
    on: "On guard",
    on_more: "Only your hands move this mouse.",
    resting: "Resting",
    resting_more: "Back on guard at {}.",
    rest: "Pause for half an hour",
    wake: "Guard again now",
    when: "If someone else moves the mouse",
    cut_switch: "Cut the internet",
    settings: "Settings",
    icon: "Icon by the clock",
    weather: "Weather",
    friend: "Who to call",
    friend_hint: "Name or number",
    startup: "Start with Windows",
    preview: "See the warning",
    donate: "Donate",
    off: "Turn off",
    title: "Someone else was moving your mouse",
    cut: "Unhand cut the internet. They can't see or touch this computer now.",
    not_cut: "Unhand stopped their hand, but couldn't cut the internet. Unplug the network cable or turn off the Wi-Fi.",
    stopped: "Unhand stopped their hand. They may still see this screen, so close the program they asked you to open.",
    only_preview: "This is only a preview. Your internet is still on.",
    hang_up: "Hang up the phone",
    call: "Call {}",
    call_someone: "Call someone you trust",
    reconnect: "Connect again",
    reconnect_hint: "Only when nobody is telling you to.",
    close: "Close",
    tip: "Unhand is on guard",
    remote_desktop: "This PC is being used through Remote Desktop, so Unhand would lock you out. Start it at the computer itself.",
};

const SPANISH: Words = Words {
    on: "En guardia",
    on_more: "Solo tus manos mueven este ratón.",
    resting: "En pausa",
    resting_more: "Vuelve a la guardia a las {}.",
    rest: "Pausar media hora",
    wake: "Volver a la guardia",
    when: "Si otra persona mueve el ratón",
    cut_switch: "Cortar internet",
    settings: "Ajustes",
    icon: "Icono junto al reloj",
    weather: "El tiempo",
    friend: "A quién llamar",
    friend_hint: "Nombre o número",
    startup: "Iniciar con Windows",
    preview: "Ver el aviso",
    donate: "Donar",
    off: "Apagar",
    title: "Otra persona estaba moviendo tu ratón",
    cut: "Unhand ha cortado internet. Ya no puede ver ni tocar este ordenador.",
    not_cut: "Unhand ha parado esa mano, pero no ha podido cortar internet. Desenchufa el cable de red o apaga el wifi.",
    stopped: "Unhand ha parado esa mano. Quizá aún vea la pantalla: cierra el programa que te pidió abrir.",
    only_preview: "Esto es solo una muestra. Tu internet sigue funcionando.",
    hang_up: "Cuelga el teléfono",
    call: "Llama a {}",
    call_someone: "Llama a alguien de confianza",
    reconnect: "Volver a conectar",
    reconnect_hint: "Solo si nadie te lo está pidiendo.",
    close: "Cerrar",
    tip: "Unhand está en guardia",
    remote_desktop: "Este PC se está usando por Escritorio remoto y Unhand te dejaría fuera. Ábrelo en el propio ordenador.",
};

const CHINESE: Words = Words {
    on: "正在守护",
    on_more: "只有你的手能动这只鼠标。",
    resting: "已暂停",
    resting_more: "{} 恢复守护。",
    rest: "暂停半小时",
    wake: "立即恢复守护",
    when: "如果有别人在动鼠标",
    cut_switch: "切断网络",
    settings: "设置",
    icon: "时钟旁的图标",
    weather: "天气",
    friend: "该打给谁",
    friend_hint: "姓名或电话",
    startup: "随 Windows 启动",
    preview: "查看警告",
    donate: "捐赠",
    off: "关闭",
    title: "刚才有别人在动你的鼠标",
    cut: "Unhand 已切断网络。对方现在看不到，也碰不到这台电脑。",
    not_cut: "Unhand 拦住了那只手，但没能切断网络。请拔掉网线，或关闭 Wi-Fi。",
    stopped: "Unhand 拦住了那只手。对方可能还看得到屏幕，请关闭他让你打开的程序。",
    only_preview: "这只是预览，你的网络没有断开。",
    hang_up: "挂断电话",
    call: "打给{}",
    call_someone: "打给你信任的人",
    reconnect: "重新联网",
    reconnect_hint: "没有人催你时，再点这里。",
    close: "关闭",
    tip: "Unhand 正在守护",
    remote_desktop: "这台电脑正通过远程桌面使用，Unhand 会把你挡在外面。请在电脑本机上打开它。",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unhand_carries_every_letter_it_needs() {
        let fonts = crate::Fonts::default();
        for language in Language::ALL {
            let words = language.words();
            for text in [
                words.on,
                words.on_more,
                words.resting,
                words.resting_more,
                words.rest,
                words.wake,
                words.when,
                words.cut_switch,
                words.settings,
                words.icon,
                words.friend,
                words.friend_hint,
                words.startup,
                words.preview,
                words.donate,
                words.off,
                words.title,
                words.cut,
                words.not_cut,
                words.stopped,
                words.only_preview,
                words.hang_up,
                words.call,
                words.call_someone,
                words.reconnect,
                words.reconnect_hint,
                words.close,
                language.name(),
            ] {
                assert!(!fonts.lacks(text), "a letter of {text:?} is missing");
            }
        }
    }
}
