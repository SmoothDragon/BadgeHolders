use flowscad::*;

use badge_holders::emit_scad;

pub fn holder_stack(xy: impl Into<XY>, r: f32) -> D3 {
    let h_layer = 0.2;
    let mut layers: Vec<D2> = Vec::new();
    let xy = xy.into();
    let mut xyi = xy.clone() + 1.0;

    for _ in 0..5 {
        xyi = xyi + 0.5 * h_layer;
        layers.push(
            D2::rounded_rectangle(xyi, r)
                .translate(-0.5 * xyi)
                .sub(D2::rounded_rectangle(xy - 10, r).translate(-0.5 * (xy - 10))),
        );
    }
    for _ in 5..(5 + 8) {
        xyi = xyi + 0.5 * h_layer;
        layers.push(
            D2::rounded_rectangle(xyi, r)
                .translate(-0.5 * xyi)
                .sub(D2::rounded_rectangle(xyi - 1.6, r).translate(-0.5 * (xyi - 1.6))),
        );
    }
    for _ in 0..2 {
        xyi = xyi - 0.5 * h_layer;
        layers.push(
            D2::rounded_rectangle(xyi, r)
                .translate(-0.5 * xyi)
                .sub(D2::rounded_rectangle(xyi - 1.6, r).translate(-0.5 * (xyi - 1.6))),
        );
    }

    D3::stack(layers, 0.2)
}

fn main() {
    let w: f32 = 54.0;
    let h: f32 = 85.6;
    let xy: XY = (w, h).into();
    let result = holder_stack(xy, 3.0);
    emit_scad(result.scad(), 512);
}
