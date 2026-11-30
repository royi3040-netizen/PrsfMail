// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use egui::{pos2, vec2};

#[test]
fn a_rect_lands_on_the_other_side() {
    let around = Rect::from_min_size(pos2(100.0, 0.0), vec2(200.0, 20.0));
    let left = Rect::from_min_size(pos2(110.0, 5.0), vec2(20.0, 10.0));
    let right = flip_rect(left, around.center().x);
    assert!(around.contains_rect(right));
    assert!(right.min.x > around.center().x && left.max.x < around.center().x);
    assert_eq!(right.width(), left.width());
    assert_eq!(flip_rect(right, around.center().x), left);
}
