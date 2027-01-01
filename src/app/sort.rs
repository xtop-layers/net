/// Active sort key for the network process table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sort {
    Total,
    Rx,
    Tx,
    Rate,
}

impl Sort {
    pub(crate) fn column(self) -> &'static str {
        match self {
            Self::Total => "total",
            Self::Rx => "rx",
            Self::Tx => "tx",
            Self::Rate => "rate",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Total => Self::Rx,
            Self::Rx => Self::Tx,
            Self::Tx => Self::Rate,
            Self::Rate => Self::Total,
        }
    }
}
