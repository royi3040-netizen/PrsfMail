// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! PrsfMail: the interface direction. In a right-to-left window the panes that sit at the start of
//! a line (the module rail, the folders, the message list) open on the right, and those at its end
//! on the left; everything else keeps its order.

/// The panel at the start of a line: on the left, or on the right in a right-to-left window.
pub(crate) fn start_panel(rtl: bool, id: impl egui::AsIdSalt) -> egui::Panel {
    if rtl { egui::Panel::right(id) } else { egui::Panel::left(id) }
}

/// The panel at the end of a line: on the right, or on the left in a right-to-left window.
pub(crate) fn end_panel(rtl: bool, id: impl egui::AsIdSalt) -> egui::Panel {
    if rtl { egui::Panel::left(id) } else { egui::Panel::right(id) }
}
