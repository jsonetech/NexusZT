#![forbid(unsafe_code)]

use rune::compose::{Compositor, Frame};
use rune_fx::{FillAnchor, Fx, FxLayer, LiquidMetalParams, Shape};

pub const SLOT: u32 = 1;
pub const WIDTH: f32 = 340.0;
pub const HEIGHT: f32 = 112.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetalFinish {
    Chrome,
    Gold,
    RoseGold,
    Gunmetal,
}

#[derive(Default)]
pub struct SpectrumCompositor {
    phase: f32,
}

impl SpectrumCompositor {
    #[inline]
    pub fn new() -> Self {
        Self { phase: 0.0 }
    }

    pub fn liquid_metal_layers(&self, finish: MetalFinish, width: f32, height: f32) -> [FxLayer; 2] {
        let params = match finish {
            MetalFinish::Chrome => LiquidMetalParams::chrome(),
            MetalFinish::Gold => LiquidMetalParams::gold(),
            MetalFinish::RoseGold => LiquidMetalParams::rose(),
            MetalFinish::Gunmetal => LiquidMetalParams::gunmetal(),
        };
        let fill_layer = Fx::fill(params.anchor(FillAnchor::Element))
            .on(Shape::capsule(0.0, 0.0, width, height))
            .at(self.phase);
        let border_layer = Fx::fill(LiquidMetalParams::chrome().border(3.0))
            .on(Shape::rounded(0.0, 0.0, width, height, 14.0))
            .at(self.phase);
        [fill_layer, border_layer]
    }
}

impl<S: 'static> Compositor<S> for SpectrumCompositor {
    fn render(&mut self, frame: &mut Frame<'_, S>) {
        self.phase = (self.phase + frame.dt as f32) % 60.0;
        frame.draw_ui();
    }
}
