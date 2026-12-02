use serde::Serialize;

use crate::text;

/// The seven geographical regions (coğrafi bölge) of Türkiye.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub enum Region {
    /// Marmara Bölgesi.
    #[serde(rename = "Marmara")]
    Marmara,
    /// Ege Bölgesi.
    #[serde(rename = "Ege")]
    Aegean,
    /// Akdeniz Bölgesi.
    #[serde(rename = "Akdeniz")]
    Mediterranean,
    /// İç Anadolu Bölgesi.
    #[serde(rename = "İç Anadolu")]
    CentralAnatolia,
    /// Karadeniz Bölgesi.
    #[serde(rename = "Karadeniz")]
    BlackSea,
    /// Doğu Anadolu Bölgesi.
    #[serde(rename = "Doğu Anadolu")]
    EasternAnatolia,
    /// Güneydoğu Anadolu Bölgesi.
    #[serde(rename = "Güneydoğu Anadolu")]
    SoutheasternAnatolia,
}

impl Region {
    /// All regions, in the conventional order.
    pub const ALL: [Self; 7] = [
        Self::Marmara,
        Self::Aegean,
        Self::Mediterranean,
        Self::CentralAnatolia,
        Self::BlackSea,
        Self::EasternAnatolia,
        Self::SoutheasternAnatolia,
    ];

    /// The Turkish name without the word "Bölgesi", for example `"İç Anadolu"`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Marmara => "Marmara",
            Self::Aegean => "Ege",
            Self::Mediterranean => "Akdeniz",
            Self::CentralAnatolia => "İç Anadolu",
            Self::BlackSea => "Karadeniz",
            Self::EasternAnatolia => "Doğu Anadolu",
            Self::SoutheasternAnatolia => "Güneydoğu Anadolu",
        }
    }

    /// The ASCII slug, for example `"ic-anadolu"`.
    #[must_use]
    pub fn slug(self) -> String {
        text::ascii_slug(self.name())
    }

    /// Find a region by its Turkish name or slug, ignoring case and accents: `"ic anadolu"`, `"İç Anadolu"` and
    /// `"IC-ANADOLU"` all match.
    #[must_use]
    pub fn find(name: &str) -> Option<Self> {
        let key = text::search_key(name);

        Self::ALL
            .into_iter()
            .find(|region| text::search_key(region.name()) == key)
    }
}

impl std::fmt::Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
