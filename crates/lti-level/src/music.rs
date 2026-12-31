//! Music of a level.

use serde::{Deserialize, Serialize};

/// A song of the soundtrack of Portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Song {
    /// "Subject Name Here".
    SubjectNameHere,
    /// "Taste of Blood".
    TasteOfBlood,
    /// "Android Hell".
    AndroidHell,
    /// "Self Esteem Fund".
    SelfEsteemFund,
    /// "Procedural Jiggle Bone".
    ProceduralJiggleBone,
    /// "4000 Degrees Kelvin".
    DegreesKelvin,
    /// "Stop What You Are Doing".
    StopWhatYouAreDoing,
    /// "Party Escort".
    PartyEscort,
    /// "You're Not a Good Person".
    NotAGoodPerson,
    /// "You Can't Escape, You Know".
    YouCantEscape,
    /// "No Cake for You".
    NoCakeForYou,
    /// "Still Alive".
    StillAlive,
}

impl Song {
    /// Every song, in the order of the list.
    pub const ALL: [Self; 12] = [
        Self::SubjectNameHere,
        Self::TasteOfBlood,
        Self::AndroidHell,
        Self::SelfEsteemFund,
        Self::ProceduralJiggleBone,
        Self::DegreesKelvin,
        Self::StopWhatYouAreDoing,
        Self::PartyEscort,
        Self::NotAGoodPerson,
        Self::YouCantEscape,
        Self::NoCakeForYou,
        Self::StillAlive,
    ];

    /// Its title, which is the same in every language.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::SubjectNameHere => "Subject Name Here",
            Self::TasteOfBlood => "Taste of Blood",
            Self::AndroidHell => "Android Hell",
            Self::SelfEsteemFund => "Self Esteem Fund",
            Self::ProceduralJiggleBone => "Procedural Jiggle Bone",
            Self::DegreesKelvin => "4000 Degrees Kelvin",
            Self::StopWhatYouAreDoing => "Stop What You Are Doing",
            Self::PartyEscort => "Party Escort",
            Self::NotAGoodPerson => "You're Not a Good Person",
            Self::YouCantEscape => "You Can't Escape, You Know",
            Self::NoCakeForYou => "No Cake for You",
            Self::StillAlive => "Still Alive",
        }
    }
}
