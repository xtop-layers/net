/// Which panel receives select_next/select_prev.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Focus {
    Processes,
    #[default]
    Interfaces,
}

impl Focus {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Processes => "processes",
            Self::Interfaces => "interfaces",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Processes => Self::Interfaces,
            Self::Interfaces => Self::Processes,
        }
    }
}
