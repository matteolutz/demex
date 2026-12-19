use gpui_kit::assets::IconNamed;

pub enum DemexIconName {
    Home,
    CallMade,
}

impl IconNamed for DemexIconName {
    fn path(self) -> gpui_kit::SharedString {
        match self {
            Self::Home => "icons/home.svg".into(),
            Self::CallMade => "icons/call-made.svg".into(),
        }
    }
}
