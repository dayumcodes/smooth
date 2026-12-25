// The shoulder geometry here is ported from PixelPerch (https://github.com/Rover1218/PixelPerch),
// src/render/shoulder.rs: the two corner pieces where a hanging notch meets the screen's edge.
//
// MIT License
//
// Copyright (c) 2026 Rover1218
//
// Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
// associated documentation files (the "Software"), to deal in the Software without restriction,
// including without limitation the rights to use, copy, modify, merge, publish, distribute,
// sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all copies or
// substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
// NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
// DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
// OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

//! The curved shoulders where a hanging notch meets the top edge: two small corner pieces with a
//! concave edge, filled with the same backdrop and tint as the glass. They sit in its outer `s`
//! pixels (the body is inset by `s`) and follow it while it moves.

use std::cell::Cell;
use std::f32::consts::FRAC_PI_2;

use windows::core::{implement, Interface, Ref, Result};
use windows::Foundation::Numerics::Vector2;
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::{ID2D1Factory, ID2D1Factory1, ID2D1Geometry};
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl};
use windows::UI::Composition::{CompositionBrush, CompositionPath, Compositor, ContainerVisual, SpriteVisual};

/// Hands a closed polygon to the compositor as a D2D geometry (a `CompositionPath` needs one).
#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct GeometrySource {
    geo: ID2D1Geometry,
    pts: Vec<Vector2>,
}

impl IGeometrySource2D_Impl for GeometrySource_Impl {}

impl IGeometrySource2DInterop_Impl for GeometrySource_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.geo.clone())
    }
    fn TryGetGeometryUsingFactory(&self, factory: Ref<'_, ID2D1Factory>) -> Result<ID2D1Geometry> {
        let f = factory.ok()?;
        polygon(&f, &self.pts)
    }
}

fn polygon(factory: &ID2D1Factory, pts: &[Vector2]) -> Result<ID2D1Geometry> {
    unsafe {
        let geo = factory.CreatePathGeometry()?;
        let sink = geo.Open()?;
        sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLines(&pts[1..]);
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        geo.cast()
    }
}

/// Points of a shoulder `s` px square: filled along the top and the side that touches the body, with
/// a quarter-circle hollow facing outward.
pub fn shoulder_points(s: f32, left: bool) -> Vec<Vector2> {
    const ARC_STEPS: usize = 24;
    let mirror = |x: f32| if left { x } else { s - x };
    let mut pts = vec![Vector2 { X: mirror(0.0), Y: 0.0 }, Vector2 { X: mirror(s), Y: 0.0 }, Vector2 { X: mirror(s), Y: s }];
    // The arc is centred on the outer bottom corner, from the inner bottom corner up to the outer top.
    for i in 1..ARC_STEPS {
        let t = -FRAC_PI_2 * i as f32 / ARC_STEPS as f32;
        pts.push(Vector2 { X: mirror(s * t.cos()), Y: s + s * t.sin() });
    }
    pts
}

/// A shoulder piece `s` px square hanging from the top edge: filled along the edge and the side that
/// touches the body, hollowed away from both. `first` is the piece at the left end.
pub fn shoulder_piece(s: f32, first: bool) -> Vec<Vector2> {
    shoulder_points(s, first)
}

struct Piece {
    root: ContainerVisual,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
}

/// The two pieces at the ends of a notch.
pub struct Shoulders {
    c: Compositor,
    factory: ID2D1Factory1,
    pieces: [Piece; 2],
    size: Cell<f32>,
}

impl Shoulders {
    pub fn new(c: &Compositor, factory: &ID2D1Factory1, parent: &ContainerVisual) -> Result<Shoulders> {
        let piece = || -> Result<Piece> {
            let root = c.CreateContainerVisual()?;
            root.SetIsVisible(false)?;
            let (backdrop, tint) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
            for v in [&backdrop, &tint] {
                v.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
                root.Children()?.InsertAtTop(v)?;
            }
            parent.Children()?.InsertAtBottom(&root)?;
            Ok(Piece { root, backdrop, tint })
        };
        Ok(Shoulders { c: c.clone(), factory: factory.clone(), pieces: [piece()?, piece()?], size: Cell::new(0.0) })
    }

    /// The same backdrop and tint the body of the glass has.
    pub fn brushes(&self, backdrop: &CompositionBrush, tint: &CompositionBrush) -> Result<()> {
        for p in &self.pieces {
            p.backdrop.SetBrush(backdrop)?;
            p.tint.SetBrush(tint)?;
        }
        Ok(())
    }

    /// Shows shoulders `s` px wide (0 hides them). They follow the glass's own place and size through
    /// the expression `at`, which is given the glass's properties as `g`.
    pub fn set_size(&self, s: f32, at: impl Fn(&str) -> Result<windows::UI::Composition::ExpressionAnimation>) -> Result<()> {
        if s <= 0.0 {
            for p in &self.pieces {
                p.root.SetIsVisible(false)?;
            }
            self.size.set(0.0);
            return Ok(());
        }
        if (s - self.size.get()).abs() > 0.01 {
            for (i, p) in self.pieces.iter().enumerate() {
                let first = i == 0;
                p.root.SetSize(Vector2 { X: s, Y: s })?;
                let geo = self.c.CreatePathGeometryWithPath(&path(&self.factory, &shoulder_piece(s, first))?)?;
                p.root.SetClip(&self.c.CreateGeometricClipWithGeometry(&geo)?)?;
                // At the glass's own corners: the left piece at its left, the right at its right.
                let ax = if first { 0.0 } else { 1.0 };
                let a = at(&format!("Vector3(g.px - g.w * g.ax + {ax} * (g.w - {s}), g.py - g.h * g.ay, 0)"))?;
                p.root.StartAnimation(&windows::core::HSTRING::from("Offset"), &a)?;
            }
            self.size.set(s);
        }
        for p in &self.pieces {
            p.root.SetIsVisible(true)?;
        }
        Ok(())
    }
}

fn path(factory: &ID2D1Factory1, pts: &[Vector2]) -> Result<CompositionPath> {
    let geo = polygon(&factory.cast()?, pts)?;
    let source: IGeometrySource2D = GeometrySource { geo, pts: pts.to_vec() }.into();
    CompositionPath::Create(&source)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_circle(p: Vector2, cx: f32, cy: f32, r: f32) -> bool {
        (((p.X - cx).powi(2) + (p.Y - cy).powi(2)).sqrt() - r).abs() < 0.01
    }

    #[test]
    fn the_left_shoulder_hugs_the_top_and_its_inner_side() {
        let p = shoulder_points(10.0, true);
        assert_eq!((p[0].X, p[0].Y), (0.0, 0.0));
        assert_eq!((p[2].X, p[2].Y), (10.0, 10.0));
        // The hollow bows toward the outer bottom corner: its midpoint lies on the circle around (0, 10).
        assert!(on_circle(p[2 + 12], 0.0, 10.0, 10.0));
        assert!(p.iter().all(|v| (0.0..=10.0).contains(&v.X) && (0.0..=10.0).contains(&v.Y)));
    }

    #[test]
    fn the_right_shoulder_mirrors_the_left() {
        let l = shoulder_points(10.0, true);
        let r = shoulder_points(10.0, false);
        for (a, b) in l.iter().zip(&r) {
            assert!((a.X - (10.0 - b.X)).abs() < 1e-4 && (a.Y - b.Y).abs() < 1e-4);
        }
    }
}
