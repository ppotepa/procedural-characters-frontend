//! Polish and English spelling-to-viseme timelines.
use crate::articulation::{Cue, Mouth};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Polish,
    English,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viseme {
    Rest,
    Closed,
    Bite,
    Open,
    Wide,
    Narrow,
    Round,
    Pucker,
    Hush,
    Teeth,
    Tongue,
    Breath,
}

impl Viseme {
    pub fn mouth(self) -> Mouth {
        use self::Viseme::*;
        Mouth::from_channels(match self {
            Rest => [0.0; 7],
            Closed => [0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 0.0],
            Bite => [15.0, 0.0, 0.0, 8.0, 12.0, 0.0, 100.0],
            Open => [88.0, 8.0, 0.0, 92.0, 0.0, 0.0, 0.0],
            Wide => [44.0, -15.0, 0.0, 36.0, 86.0, 0.0, 0.0],
            Narrow => [16.0, 20.0, 0.0, 12.0, 36.0, 0.0, 0.0],
            Round => [54.0, 86.0, 0.0, 40.0, 0.0, 0.0, 0.0],
            Pucker => [25.0, 100.0, 0.0, 18.0, 8.0, 0.0, 0.0],
            Hush => [14.0, 58.0, 0.0, 10.0, 24.0, 0.0, 0.0],
            Teeth => [21.0, -6.0, 0.0, 13.0, 68.0, 0.0, 0.0],
            Tongue => [39.0, 5.0, 0.0, 26.0, 0.0, 88.0, 0.0],
            Breath => [8.0, 5.0, 0.0, 5.0, 0.0, 0.0, 0.0],
        })
    }
}

pub struct Caption {
    pub text: String,
    pub viseme: Viseme,
    pub final_release: bool,
}

pub struct PhraseTimeline {
    pub language: Language,
    pub cues: Vec<Cue>,
    pub captions: Vec<Caption>,
    pub duration: f64,
}

fn whitespace(c: char) -> bool {
    matches!(c,'\u{9}'..='\u{d}'|' '|'\u{a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|
        '\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}

fn sentence(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…')
}
fn punctuation(c: char) -> bool {
    sentence(c) || matches!(c, ',' | ':' | ';' | '—' | '–' | '-')
}

fn digraph(a: char, b: char, language: Language) -> Option<Viseme> {
    use Viseme::*;
    match (language, a, b) {
        (Language::Polish, 'd', 'ź' | 'z') | (Language::Polish, 'c', 'h') => Some(Narrow),
        (Language::Polish, 'd', 'ż')
        | (Language::Polish, 'c', 'z')
        | (Language::Polish, 'r', 'z')
        | (Language::Polish, 's', 'z') => Some(Hush),
        (Language::English, 's', 'h') | (Language::English, 'c', 'h') => Some(Hush),
        (Language::English, 't', 'h') => Some(Teeth),
        (Language::English, 'p', 'h') => Some(Bite),
        _ => None,
    }
}

fn letter(c: char, language: Language) -> Viseme {
    use Viseme::*;
    match c {
        'm' | 'b' | 'p' => Closed,
        'w' if language == Language::English => Round,
        'w' | 'f' | 'v' => Bite,
        'a' | 'ą' => Open,
        'e' | 'ę' => Wide,
        'i' | 'y' => Narrow,
        'o' => Round,
        'ó' | 'u' => Pucker,
        's' | 'z' | 'c' => Teeth,
        'l' | 't' | 'd' | 'n' => Tongue,
        _ => Rest,
    }
}

/// Preserve the original caption case while classifying lowercase sound tokens.
pub fn phrase_timeline(text: &str, typing: bool, language: Language) -> PhraseTimeline {
    let source = text.trim_matches(whitespace);
    let mut original = String::new();
    let mut previous_space = false;
    for c in source.chars() {
        let space = whitespace(c);
        if !space || !previous_space {
            original.push(if space { ' ' } else { c });
        }
        previous_space = space;
    }
    let display: Vec<_> = original.encode_utf16().collect();
    let lower: Vec<_> = original.to_lowercase().chars().collect();
    let mut result = PhraseTimeline {
        language,
        cues: Vec::new(),
        captions: Vec::new(),
        duration: 0.0,
    };
    let mut i = 0;
    let mut offset = 0;
    let mut word = 0;
    while i < lower.len() {
        let c = lower[i];
        let (end, ms, viseme, pause, boundary, sentence_end) = if c == ' ' {
            word += 1;
            (
                i + 1,
                if typing { 220.0 } else { 92.0 },
                Viseme::Rest,
                true,
                true,
                false,
            )
        } else if punctuation(c) {
            let end = (i + 1..lower.len())
                .find(|&j| !punctuation(lower[j]))
                .unwrap_or(lower.len());
            let end_sentence = lower[i..end].iter().copied().any(sentence);
            (
                end,
                if end_sentence { 480.0 } else { 300.0 },
                Viseme::Breath,
                true,
                true,
                end_sentence,
            )
        } else {
            let pair = lower.get(i + 1).and_then(|&b| digraph(c, b, language));
            let viseme = pair.unwrap_or_else(|| letter(c, language));
            let ms = if typing {
                125.0
            } else {
                match viseme {
                    Viseme::Closed => 90.0,
                    Viseme::Open | Viseme::Round | Viseme::Pucker | Viseme::Wide => 145.0,
                    _ => 88.0,
                }
            };
            (
                i + 1 + usize::from(pair.is_some()),
                ms,
                viseme,
                false,
                false,
                false,
            )
        };
        let length: usize = lower[i..end].iter().map(|c| c.len_utf16()).sum();
        let display_end = (offset + length).min(display.len());
        let caption = String::from_utf16_lossy(&display[offset..display_end]);
        offset = display_end;
        result.captions.push(Caption {
            text: caption,
            viseme,
            final_release: false,
        });
        result.cues.push(Cue {
            start: result.duration,
            duration: ms,
            mouth: viseme.mouth(),
            pause,
            boundary,
            sentence_end,
            word_index: word,
        });
        result.duration += ms;
        i = end;
    }
    let ms = if typing { 650.0 } else { 420.0 };
    result.captions.push(Caption {
        text: String::new(),
        viseme: Viseme::Rest,
        final_release: true,
    });
    result.cues.push(Cue {
        start: result.duration,
        duration: ms,
        mouth: Mouth::default(),
        pause: true,
        boundary: true,
        sentence_end: false,
        word_index: word,
    });
    result.duration += ms;
    result
}

#[test]
fn matches_javascript_timeline_and_captions() {
    fn decode(hex: &str) -> String {
        let bytes: Vec<_> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        String::from_utf8(bytes).unwrap()
    }
    let mut timeline: Option<PhraseTimeline> = None;
    let mut index = 0;
    for line in include_str!("../../fixtures/speech.tsv").lines() {
        let fields: Vec<_> = line.split(char::from(9)).collect();
        if fields[0] == "timeline" {
            if let Some(previous) = &timeline {
                assert_eq!(index, previous.cues.len());
            }
            let next = phrase_timeline(
                &decode(fields[4]),
                fields[2] == "1",
                if fields[1] == "EN" {
                    Language::English
                } else {
                    Language::Polish
                },
            );
            assert_eq!(next.duration, fields[3].parse::<f64>().unwrap());
            timeline = Some(next);
            index = 0;
        } else {
            let item = timeline.as_ref().unwrap();
            let cue = item.cues[index];
            let caption = &item.captions[index];
            assert_eq!(cue.start, fields[1].parse::<f64>().unwrap());
            assert_eq!(cue.duration, fields[2].parse::<f64>().unwrap());
            assert_eq!(format!("{:?}", caption.viseme).to_uppercase(), fields[3]);
            assert_eq!(cue.pause, fields[4] == "1");
            assert_eq!(cue.boundary, fields[5] == "1");
            assert_eq!(cue.sentence_end, fields[6] == "1");
            assert_eq!(caption.final_release, fields[7] == "1");
            assert_eq!(cue.word_index, fields[8].parse::<usize>().unwrap());
            assert_eq!(caption.text, decode(fields[9]));
            index += 1;
        }
    }
    assert_eq!(index, timeline.unwrap().cues.len());
}
