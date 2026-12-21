use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Ease { Linear, In, Out, InOut, Bounce, Elastic, Hold }
pub const EASES: [Ease; 7] = [Ease::Linear, Ease::In, Ease::Out, Ease::InOut, Ease::Bounce, Ease::Elastic, Ease::Hold];

impl Ease {
    pub fn apply(self, x: f32) -> f32 {
        match self {
            Ease::Linear => x,
            Ease::In => x * x * x,
            Ease::Out => 1.0 - (1.0 - x).powi(3),
            Ease::InOut => x * x * (3.0 - 2.0 * x),
            Ease::Bounce => {
                let (n, d) = (7.5625, 2.75);
                if x < 1.0 / d { n * x * x }
                else if x < 2.0 / d { let x = x - 1.5 / d; n * x * x + 0.75 }
                else if x < 2.5 / d { let x = x - 2.25 / d; n * x * x + 0.9375 }
                else { let x = x - 2.625 / d; n * x * x + 0.984375 }
            }
            Ease::Elastic => if x <= 0.0 || x >= 1.0 { x } else {
                2f32.powf(-10.0 * x) * ((x * 10.0 - 0.75) * 2.0 * PI / 3.0).sin() + 1.0
            },
            Ease::Hold => 0.0,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Key { pub t: f32, pub v: f32, pub ease: Ease }

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Prop { pub base: f32, pub keys: Vec<Key> }

impl Prop {
    pub fn new(base: f32) -> Self { Prop { base, keys: vec![] } }
    pub fn at(&self, t: f32) -> f32 {
        let k = &self.keys;
        let Some(first) = k.first() else { return self.base };
        if t <= first.t { return first.v; }
        for w in k.windows(2) {
            if t < w[1].t {
                let x = (t - w[0].t) / (w[1].t - w[0].t);
                return w[0].v + (w[1].v - w[0].v) * w[0].ease.apply(x);
            }
        }
        k[k.len() - 1].v
    }
    pub fn find(&self, t: f32) -> Option<usize> { self.keys.iter().position(|k| (k.t - t).abs() < 0.02) }
    pub fn set(&mut self, t: f32, v: f32, ease: Ease) {
        if let Some(i) = self.find(t) { self.keys[i].v = v; self.keys[i].ease = ease; }
        else {
            self.keys.push(Key { t, v, ease });
            self.keys.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind { Rect, Circle, Triangle, Star, Text }

pub const NAMES: [&str; 8] = ["X", "Y", "Skala", "Rotasi", "Opacity", "Shake", "Swing", "Pulse"];
pub const RANGES: [(f32, f32); 8] = [(-540.0, 540.0), (-960.0, 960.0), (0.0, 5.0), (-720.0, 720.0), (0.0, 1.0), (0.0, 100.0), (0.0, 90.0), (0.0, 1.0)];

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub kind: Kind,
    pub text: String,
    pub color: [u8; 3],
    pub start: f32,
    pub end: f32,
    pub visible: bool,
    pub props: [Prop; 8],
}

impl Layer {
    pub fn new(kind: Kind, end: f32) -> Self {
        let d = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        Layer { kind, text: "SHIN".into(), color: [255, 90, 120], start: 0.0, end, visible: true, props: d.map(Prop::new) }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Project { pub duration: f32, pub bg: [u8; 3], pub layers: Vec<Layer> }

impl Default for Project {
    fn default() -> Self { Project { duration: 5.0, bg: [18, 18, 28], layers: vec![Layer::new(Kind::Star, 5.0)] } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyframes_interpolate() {
        let mut p = Prop::new(3.0);
        assert_eq!(p.at(1.0), 3.0);
        p.set(2.0, 10.0, Ease::Linear);
        p.set(0.0, 0.0, Ease::Linear);
        assert_eq!(p.at(1.0), 5.0);
        assert_eq!(p.at(9.0), 10.0);
    }
}
