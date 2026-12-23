//! What is not drawn in its own form yet is drawn as its nearest relation. A line goes away with each new drawing;
//! the file goes with the last one.
use crate::character::{Beard, Cut, Hat, Neckline, Outfit, Person, Weave};

pub(super) fn stand_in(person: &mut Person) {
    person.cut = match person.cut {
        Cut::CloseCurls | Cut::Ringlets => Cut::Curls,
        Cut::Bowl => Cut::Bob,
        Cut::Undercut => Cut::SidePart,
        Cut::CentrePart | Cut::HalfUp => Cut::Long,
        Cut::HighTail => Cut::Ponytail,
        Cut::Crown | Cut::LowBun => Cut::Bun,
        Cut::Receding | Cut::Tonsure | Cut::Forelock | Cut::Shaved => Cut::Buzz,
        own => own,
    };
    person.hat = person.hat.map(|hat| match hat {
        Hat::Coif | Hat::Kerchief | Hat::Headscarf | Hat::Hood | Hat::FeltCap | Hat::Helmet => {
            Hat::Beanie
        }
        Hat::Brimmed => Hat::Fedora,
        Hat::Straw => Hat::Bucket,
        own => own,
    });
    person.beard = person.beard.map(|beard| match beard {
        Beard::Moustache | Beard::LongMoustache => Beard::Goatee,
        Beard::Sideburns => Beard::Stubble,
        Beard::Trimmed | Beard::Long | Beard::Braided => Beard::Full,
        own => own,
    });
    person.outfit = match person.outfit {
        _ if person.wear.weave == Weave::Stripes => Outfit::Stripes,
        Outfit::Tunic | Outfit::Kaftan | Outfit::Robe | Outfit::FurCoat | Outfit::Jerkin => {
            Outfit::Plain(Neckline::Crew)
        }
        Outfit::LacedShirt => Outfit::Plain(Neckline::V),
        Outfit::Gown => Outfit::Plain(Neckline::Scoop),
        Outfit::Mail => Outfit::Sweater,
        own => own,
    };
}
