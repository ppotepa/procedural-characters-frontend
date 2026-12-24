//! How each outfit is cut: hem, front, collar, sleeves, belt and what it is made of.
use super::person::Outfit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    None,
    Neck,
    Laces,
    Clasps,
    Bodice,
    Fold,
    Open,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Belt {
    None,
    Leather,
    Sash,
    Cord,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleeve {
    Plain,
    Full,
    Wide,
    /// The sleeve of a shirt under the coat.
    Linen,
    Short,
}
/// Where a border is sewn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    None,
    Hem,
    Front,
    All,
}
/// What the coat is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    Cloth,
    Leather,
    Plate,
    Mail,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collar {
    None,
    Linen,
    Trim,
    Coat,
}

/// How an outfit is cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clothes {
    /// The height of the hem, in trunk lengths above the hips, for legs of the usual length beside the trunk.
    pub hem: f64,
    pub front: Front,
    pub trim: Trim,
    pub collar: Collar,
    pub sleeve: Sleeve,
    pub belt: Belt,
    pub coat: Coat,
    /// How wide the skirt falls, and in how many folds.
    pub wide: f64,
    pub pipes: f64,
    pub bust: bool,
    pub fur: bool,
    pub seams: bool,
    pub quilted: bool,
}
pub const HIP: f64 = -0.26;
pub const THIGH: f64 = -0.62;
pub const KNEE: f64 = -0.92;
pub const ANKLE: f64 = -1.3;

impl Clothes {
    /// Plate does not fold.
    pub fn stiff(&self) -> bool {
        self.coat == Coat::Plate
    }
    pub fn of(outfit: Outfit) -> Self {
        let plain = Clothes {
            hem: THIGH,
            front: Front::None,
            trim: Trim::None,
            collar: Collar::None,
            sleeve: Sleeve::Plain,
            belt: Belt::Leather,
            coat: Coat::Cloth,
            wide: 1.0,
            pipes: 13.0,
            bust: false,
            fur: false,
            seams: false,
            quilted: false,
        };
        match outfit {
            Outfit::Tunic => Clothes {
                front: Front::Neck,
                trim: Trim::Hem,
                ..plain
            },
            Outfit::LacedShirt => Clothes {
                hem: HIP,
                front: Front::Laces,
                collar: Collar::Linen,
                sleeve: Sleeve::Full,
                ..plain
            },
            Outfit::Kaftan => Clothes {
                hem: KNEE,
                front: Front::Clasps,
                trim: Trim::All,
                collar: Collar::Trim,
                belt: Belt::Sash,
                pipes: 9.0,
                ..plain
            },
            Outfit::Gown => Clothes {
                hem: ANKLE,
                front: Front::Bodice,
                trim: Trim::Hem,
                sleeve: Sleeve::Wide,
                belt: Belt::Cord,
                wide: 1.2,
                pipes: 15.0,
                bust: true,
                ..plain
            },
            Outfit::Robe => Clothes {
                hem: ANKLE,
                front: Front::Fold,
                trim: Trim::Front,
                sleeve: Sleeve::Wide,
                belt: Belt::Cord,
                wide: 1.06,
                pipes: 12.0,
                ..plain
            },
            Outfit::FurCoat => Clothes {
                hem: KNEE,
                front: Front::Open,
                fur: true,
                wide: 1.1,
                pipes: 9.0,
                ..plain
            },
            Outfit::Jerkin => Clothes {
                hem: HIP,
                front: Front::Laces,
                sleeve: Sleeve::Linen,
                seams: true,
                coat: Coat::Leather,
                ..plain
            },
            Outfit::Gambeson => Clothes {
                front: Front::Clasps,
                collar: Collar::Coat,
                pipes: 8.0,
                quilted: true,
                ..plain
            },
            Outfit::Plate => Clothes {
                coat: Coat::Plate,
                wide: 0.98,
                ..plain
            },
            Outfit::Mail => Clothes {
                coat: Coat::Mail,
                sleeve: Sleeve::Short,
                pipes: 10.0,
                ..plain
            },
        }
    }
}
