use crate::{
    articulation::Activity,
    emotion::Relation,
    performance::{IdleWeights, RestingExpression},
    scene::{IdleProfile, Scene, SceneSampler, SceneSettings},
    speech::Language,
};
use std::cell::RefCell;

const INPUT_LEN: usize = 36;
thread_local! {
    static INPUT:RefCell<[f64;INPUT_LEN]>=const{RefCell::new([0.0;INPUT_LEN])};
    static TEXT:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
    static SCENES:RefCell<Vec<Option<(Scene,SceneSampler)>>>=const{RefCell::new(Vec::new())};
    static OUTPUT:RefCell<[f64;28]>=const{RefCell::new([0.0;28])};
}

#[no_mangle]
pub extern "C" fn scene_input() -> *mut f64 {
    INPUT.with_borrow_mut(|input| input.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn scene_text(bytes: usize) -> *mut u8 {
    if bytes > 65536 {
        return std::ptr::null_mut();
    }
    TEXT.with_borrow_mut(|text| {
        text.resize(bytes, 0);
        text.as_mut_ptr()
    })
}

// Text input is a UTF-8 tuple separated by newlines. The text itself
// occupies the last slot and may contain newlines.
#[no_mangle]
pub extern "C" fn scene_prepare() -> usize {
    let computed=INPUT.with_borrow(|input|TEXT.with_borrow(|bytes|{
        let text=std::str::from_utf8(bytes).ok()?;
        let mut fields=text.splitn(3,'\n');
        let mood=fields.next()?;
        let reaction=fields.next()?;
        let text=fields.next()?;
        let &[phase,smile,lids,brow,asym,corner,actor,mode,language,reaction_at,activity_at,
            energy,stress,intensity,trust,close,mask,idle,repeat,muted,aim_x,aim_y,spacing,snap,
            eyes,turn,blink,tilt,weight_brow,breath,nod,echo,hair,has_aim,_,_]=input;
        let activity=match mode {0.0=>None,1.0=>Some(Activity::Speech),2.0=>Some(Activity::Typing),_=>return None};
        let scene=Scene::new(SceneSettings{
            mood,reaction:(!reaction.is_empty()).then_some(reaction),reaction_at,activity,
            text,language:if language==0.0 {Language::Polish}else{Language::English},activity_at,
            energy,stress,intensity,relation:Relation{trust,close,mask},idle:idle!=0.0,
            idle_profile:IdleProfile{weights:IdleWeights{eyes,turn,blink,tilt,brow:weight_brow,breath,nod,echo},
                spacing,snap:snap!=0.0,hair},
            repeat:repeat!=0.0,muted:muted!=0.0,aim:(has_aim!=0.0).then_some([aim_x,aim_y]),
        }).ok()?;
        let sampler=SceneSampler::new(RestingExpression{phase,smile,lids,brow,asym,corner},actor as usize).ok()?;
        Some((scene,sampler))
    }));
    let Some(prepared) = computed else {
        return 0;
    };
    SCENES.with_borrow_mut(|scenes| {
        if let Some(index) = scenes.iter().position(Option::is_none) {
            scenes[index] = Some(prepared);
            index + 1
        } else {
            scenes.push(Some(prepared));
            scenes.len()
        }
    })
}

#[no_mangle]
pub extern "C" fn scene_release(handle: usize) {
    if handle == 0 {
        return;
    }
    SCENES.with_borrow_mut(|scenes| {
        if let Some(scene) = scenes.get_mut(handle - 1) {
            *scene = None;
        }
    });
}

#[no_mangle]
pub extern "C" fn scene_sample(handle: usize, time_ms: f64, step_ms: f64) -> *const f64 {
    if handle == 0 {
        return std::ptr::null();
    }
    let computed = SCENES.with_borrow(|scenes| {
        let (scene, sampler) = scenes.get(handle - 1)?.as_ref()?;
        sampler.sample(scene, time_ms, step_ms).ok()
    });
    let Some(frame) = computed else {
        return std::ptr::null();
    };
    let p = frame.pose;
    let a = p.activity;
    let hair = frame.hair_swing.unwrap_or([0.0; 2]);
    OUTPUT.with_borrow_mut(|output| {
        output[..7].copy_from_slice(&a.mouth.channels());
        output[7..].copy_from_slice(&[
            a.gaze,
            a.vertical,
            a.lids,
            a.tilt,
            a.brow,
            a.nod,
            a.cheek,
            p.smile,
            p.asym,
            p.corner_left,
            p.corner_right,
            p.breath,
            p.blink,
            p.follow_yaw,
            p.follow_pitch,
            p.worry,
            p.teeth,
            p.tension,
            hair[0],
            hair[1],
            f64::from(frame.hair_swing.is_some()),
        ]);
        output.as_ptr()
    })
}
