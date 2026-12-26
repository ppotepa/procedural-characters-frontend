//! A person put together: skeleton, clothes, head, hair and what they carry, as sheets in a scene.
use super::actor::{Actor, Body};
use super::cloth::{tube, Tube};
use super::clothes::Clothes;
use super::math::{
    add, apart, app, bump, clamp, dot, len, mixv, mm, mul, noise, rx, ry, step, sub, unit, M3, RAD,
    ROUND, V3,
};
use super::person::{Colors, Hat, Person, Rgb};
use super::picture::{Frame, Marks, Painter, Picture};
use super::pose::{Pose, Skeleton, L, R};
use super::scene::{Drawing, Scene, Stuff, Vertex};
use super::trunk::{axis, Trunk, Wearer};
use super::{bench, clump, drape, dress, hair, hats, lying::Lying, over, skull};
use std::ops::Range;

/// A colour between two.
pub fn blend(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| {
        (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t + 0.5).floor() as u8
    })
}

/// Materials that more than one part uses.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mats {
    pub skin: usize,
    /// Hair and beard as masses, with their strands painted along the flow.
    pub mane: usize,
    pub beard: usize,
    pub band: usize,
    pub fur: usize,
    pub coat: usize,
}

/// A person while they are put together. The scene goes beside it, so that both can be changed.
pub struct Build<'a> {
    pub who: &'a Actor<'a>,
    pub pose: &'a Pose,
    pub clock: f64,
    pub k: Skeleton,
    /// A moment ago: loose things come after.
    pub past: Skeleton,
    pub view: M3,
    /// The view of one who stands on the same ground, how far the body has been laid down, and how far it goes then to
    /// touch the ground.
    pub stand: M3,
    pub down: f64,
    pub shift: V3,
    /// Up, as it is seen.
    pub up: V3,
    /// The time in the cycle, in radians.
    pub beat: f64,
    pub clothes: Clothes,
    /// The colours of the person, the hair as grey as it is.
    pub colors: Colors,
    pub mats: Mats,
    /// Where among the vertices the legs, the sleeves, the fur at their ends, a wrapped cloth on the head and other things lie that later
    /// parts must rest on.
    pub limbs: Vec<Range<usize>>,
    pub sleeves: Vec<Range<usize>>,
    pub fringes: Vec<Range<usize>>,
    pub wrapped: Option<Range<usize>>,
    pub marks: Vec<Range<usize>>,
    pub trunk: Trunk,
    /// What is sewn and tied on the trunk.
    pub trimmings: Range<usize>,
    pub lying: Lying,
    pub skull: skull::Skull,
    pub growth: hair::Growth,
    pub load: Option<over::Load>,
}

impl<'a> Build<'a> {
    fn new(scene: &mut Scene, who: &'a Actor<'a>, pose: &'a Pose, clock: f64, seen: &Seen) -> Self {
        let (person, style) = (who.person, who.style);
        let stand = mm(&rx(seen.pitch * RAD), &ry(seen.yaw * RAD));
        let down = pose.down();
        let view = if down > 0.0 {
            mm(&stand, &pose.lay())
        } else {
            stand
        };
        let body = Body::new(person, style);
        let k = Skeleton::new(&body, pose, &view);
        let past = if style.drag > 0.0 {
            Skeleton::new(&body, &who.after(-0.11).pose(clock - 0.11), &view)
        } else {
            k.clone()
        };
        // who knows how grey the hair is says so; else the years do
        let by_age = clamp((person.age - 44.0) / 30.0, 0.0, 1.0);
        let grey = person.grey.map_or(by_age, |g| clamp(g, 0.0, 1.0));
        let mut colors = person.colors;
        // grey comes evenly over the head, or in strands of its own among hair that keeps its colour: of one head as
        // grey as `grey`, `even` is how far all of it pales and `strands` the share of what is left that is grey
        const SILVER: [u8; 3] = [0xcf, 0xcc, 0xc6];
        let salt = clamp(person.hair.salt, 0.0, 1.0);
        let parted = |grey: f64| {
            // (hair that keeps its colour among grey strands has lost some of it too)
            let even = grey * (1.0 - 0.6 * salt);
            (even, (grey - even) / (1.0 - even).max(1e-9))
        };
        let (even, strands) = parted(grey);
        let grey_beard = clamp(grey + person.whiskers.grey, 0.0, 1.0);
        let (even_beard, strands_beard) = parted(grey_beard);
        let silver = scene.material(
            blend(colors.hair, SILVER, 0.8).map(f64::from),
            Stuff::Hair,
            None,
        );
        // a beard is a little warmer than the hair of the head, until it greys
        let warm = blend(colors.hair, SILVER, even_beard * 0.92);
        let warm = blend(warm, [0x6a, 0x3a, 0x1c], 0.12 * (1.0 - grey_beard));
        colors.hair = blend(colors.hair, SILVER, even * 0.92);
        // hair that is thin lets the skin show between its strands: none of it on a full head, most of the threads
        // on one nearly bare
        let thin = 0.6 * clamp((person.hair.skin - 0.1) / 0.6, 0.0, 1.0);
        let scalp = scene.material(
            blend(colors.skin, colors.hair, 0.25).map(f64::from),
            Stuff::Skin,
            None,
        );
        let ropes = clamp(person.hair.ropes, 0.0, 1.0);
        let long = person.hair.long();
        let wide = clump::ROPE * clamp(person.hair.lock, 0.02, 0.09) / 0.05;
        let paint = |strands: f64, tips: f64, thin: f64, ropes: f64| {
            let paint = clump::Paint {
                sheen: clamp(person.hair.sheen, 0.0, 2.0),
                tips,
                strands: (strands > 0.0).then_some((silver, strands)),
                thin: (thin > 0.0).then_some((scalp, thin)),
                ropes: (ropes > 0.0).then_some((scalp, ropes, long, wide)),
            };
            let drawing: Drawing = Box::new(move |u, v, hit| clump::streaks(u, v, hit, &paint));
            Some(drawing)
        };
        let skin: Drawing =
            Box::new(|u, v, hit| hit.light += (noise(u * 0.05, v * 12.0) - 0.5) * 0.07);
        let mats = Mats {
            skin: scene.material(colors.skin.map(f64::from), Stuff::Skin, Some(skin)),
            mane: scene.material(
                colors.hair.map(f64::from),
                Stuff::Hair,
                paint(strands, clamp(person.hair.tips, 0.0, 0.4), thin, ropes),
            ),
            beard: scene.material(
                warm.map(f64::from),
                Stuff::Hair,
                paint(strands_beard, 0.0, 0.0, 0.0),
            ),
            band: scene.material(colors.ribbon.map(f64::from), Stuff::Cloth, None),
            fur: scene.material(
                colors.fur.map(f64::from),
                Stuff::Hair,
                Some(Box::new(hair::lock_grain)),
            ),
            coat: 0,
        };
        let lying = Lying::new(k.j.chest, k.f.chest, body.trunk);
        Self {
            who,
            pose,
            clock,
            up: view[1],
            view,
            stand,
            down,
            shift: [0.0; 3],
            beat: ROUND * who.phase,
            clothes: Clothes::of(person.outfit),
            colors,
            mats,
            limbs: Vec::new(),
            sleeves: Vec::new(),
            fringes: Vec::new(),
            wrapped: None,
            marks: Vec::new(),
            trunk: Trunk::default(),
            trimmings: 0..0,
            lying,
            skull: skull::Skull::new(person, who.style),
            growth: hair::Growth::new(person),
            load: None,
            k,
            past,
        }
    }

    /// From the figure's own space to what is seen.
    pub fn put(&self, v: V3) -> V3 {
        app(&self.view, v)
    }
    /// A place on the head, in head heights from its middle: to the left, up, forward.
    pub fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        add(
            self.k.j.head,
            app(&self.k.f.head, mul([x, y, z], self.k.m.h)),
        )
    }
    /// A width that goes with how thick the limbs are.
    pub fn r(&self, x: f64) -> f64 {
        x * self.k.m.thick
    }

    /// The trunk and all that is sewn and tied on it.
    pub fn worn(&self) -> [Range<usize>; 2] {
        [self.trunk.range.clone(), self.trimmings.clone()]
    }

    /// How far a body that lies has to go to touch the ground, its hips over the place where it stood.
    fn to_ground(&self, body: &[Vertex]) -> V3 {
        let (n, a) = (self.stand[1], self.view[1]);
        let low = dot(self.at(0.0, 0.0, 0.0), n) - self.k.m.h * 0.52;
        let low = body.iter().fold(low, |low, v| low.min(dot(v.place(), n)));
        add(
            mul(n, -low * step(0.0, 0.08, self.down)),
            mul(sub(a, mul(n, dot(a, n))), -self.k.m.hip_y),
        )
    }

    /// The two ends of the neck: low in the trunk and high in the head. A neck leans forward.
    fn neck_line(&self) -> [V3; 2] {
        let (a, b) = (axis(&self.k, self.up, 0.86), self.at(0.0, -0.2, -0.07));
        let lean = len(sub(b, a)) * (self.who.style.stoop * RAD).tan();
        let ahead = self.k.f.chest[2];
        // more of it goes to the foot, so that the top stays under the chin
        [sub(a, mul(ahead, 0.6 * lean)), add(b, mul(ahead, 0.4 * lean))]
    }

    /// How thick the neck is half way up: thinner on a child, and as thick as the person's own.
    fn neck_radius(&self) -> f64 {
        let (own, young) = (self.who.person.neck, self.who.person.young());
        self.r(0.0355) * own * (1.0 - 0.25 * young) * self.who.style.throat
    }

    fn neck(&self, scene: &mut Scene) {
        let [a, b] = self.neck_line();
        let make = Tube::new(9.0, 14.0, self.k.f.chest[0]);
        let way = move |v: f64| [mixv(a, b, v), unit(sub(b, a))];
        let radius = self.neck_radius();
        // a thick neck widens less at its foot, which stays inside the trunk
        let flare = (0.22 - 0.6 * (self.who.style.throat - 1.0)).clamp(0.06, 0.22);
        tube(scene, "neck", self.mats.skin, &way, &make, |v, a| {
            let cord = 0.09 * bump(apart(a, 0.0) - 38.0, 14.0) * bump(v - 0.6, 0.4);
            radius
                * (1.0 + flare * (1.0 - step(0.0, 0.5, v)))
                * (1.0 + cord)
        });
    }
}

/// From where a person is seen, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub yaw: f64,
    pub pitch: f64,
}

/// Puts a person into a scene and tells where the places are that the drawing asks for.
fn figure(scene: &mut Scene, who: &Actor, pose: &Pose, clock: f64, seen: &Seen) -> Marks {
    let mut b = Build::new(scene, who, pose, clock, seen);
    let from = scene.vertices.len();
    dress::legs(scene, &mut b);
    b.mats.coat = dress::coat(scene, &b);
    let lap = pose
        .seat
        .map(|hips| drape::Lap::new(&b.k, &b.view, hips, who.person.size()));
    let wearer = Wearer {
        style: who.style,
        build: who
            .style
            .shown(who.person.build, who.style.girth, Person::BUILD),
        age: who.person.age,
        bust: who.person.bust,
        waist: who.person.waist,
        walks: who.action.moves(),
        throat: b.neck_radius(),
        nape: b.neck_line(),
        k: &b.k,
        past: &b.past,
        up: b.up,
        down: b.down,
        ground: b.stand[1],
        beat: b.beat,
    };
    // the skirt of one who sits is not pushed out by the legs where it hangs: it is bent over them as it is sewn
    let limbs: &[Range<usize>] = if pose.seat.is_some() { &[] } else { &b.limbs };
    b.trunk = Trunk::new(scene, &wearer, &b.clothes, b.mats.coat, limbs);
    let first = scene.vertices.len();
    dress::arms(scene, &mut b);
    let arms = first..scene.vertices.len();
    let laid = b
        .trunk
        .cover(scene, b.mats.coat, &b.sleeves, b.k.f.chest[1], 0.08);
    dress::trimmings(scene, &mut b);
    b.trimmings = laid.end..scene.vertices.len();
    b.lying.mark(scene, laid, None);
    // hair lies over the collar and the fur, not in them; a coif covers both
    if who.person.hat != Hat::Coif {
        b.lying.mark(scene, b.trimmings.clone(), None);
    }
    b.lying
        .mark(scene, arms, Some(&[b.k.j.shoulder[L], b.k.j.shoulder[R]]));
    b.lying.settle();
    // a cloak lies on a hood, hair on both, a pack on all
    let hat = hats::hat(scene, &mut b);
    if let Some(range) = b.wrapped.clone() {
        b.lying.mark(scene, range, None);
    }
    b.load = over::load_place(&b);
    over::over(scene, &mut b);
    for range in b.marks.clone() {
        b.lying.mark(scene, range, None);
    }
    b.lying.settle();
    if b.down > 0.0 {
        b.shift = b.to_ground(&scene.vertices[from..]);
    }
    if pose.seat.is_none() {
        over::carry(scene, &mut b);
    }
    b.neck(scene);
    let whole = !hats::full(who.person.hat);
    if whole {
        skull::head(scene, &mut b);
    }
    hair::hair(scene, &mut b, &hat);
    if whole {
        hair::beard(scene, &mut b);
    }
    if who.person.bandage {
        hats::bandage(scene, &mut b);
    }
    if who.place {
        bench::station(scene, &mut b);
    }
    if let Some(lap) = &lap {
        drape::settle(scene, from, b.worn(), lap);
    }
    // laid on the ground if it lies, as tall as its age and its own height, and where it stands among others
    let (size, shift) = (who.person.size(), b.shift);
    let place = who.at.map_or([0.0; 3], |[x, z]| {
        let way = mm(&rx(seen.pitch * RAD), &ry(seen.yaw * RAD - who.turn));
        app(&way, [x, 0.0, z])
    });
    let set = |p: V3| add(mul(add(p, shift), size), place);
    if who.at.is_some() || b.down > 0.0 || size != 1.0 {
        for v in &mut scene.vertices[from..] {
            v.at = set(v.place()).map(|x| x as f32);
        }
    }
    Marks {
        head: set(b.k.j.head),
        shoulders: b.k.j.shoulder.map(set),
        thick: b.k.m.thick * size,
    }
}

/// Puts a person as they are at a moment into a scene.
pub fn build_figure(scene: &mut Scene, who: &Actor, clock: f64, seen: &Seen) -> Marks {
    let pose = who.pose(clock);
    // half way from one action to another the one tool goes and the other comes
    let shown = match &who.from {
        Some(from) if from.share < 0.5 => &from.was,
        _ => who,
    };
    figure(scene, shown, &pose, clock, seen)
}

/// A picture of one or several people who stand in one scene, drawn in the style of the first.
///
/// In a scene of several, `at` and `turn` of each say where they stand and which way they face.
pub fn paint(
    painter: &mut Painter,
    who: &[Actor],
    clock: f64,
    seen: &Seen,
    frame: Frame,
) -> Option<Picture> {
    let style = who.first()?.style;
    let fine = if frame.tall < 140.0 && frame.close.is_none() {
        0.8
    } else {
        1.0
    };
    let mut scene = Scene::new(fine);
    let mut marks = Vec::new();
    for (i, one) in who.iter().enumerate() {
        if i > 0 {
            scene.prefix = format!("{}:", i + 1);
        }
        let seen = Seen {
            yaw: seen.yaw + one.turn / RAD,
            ..*seen
        };
        marks.push(build_figure(&mut scene, one, clock, &seen));
    }
    Some(painter.paint(&scene, &marks, style, frame))
}
