//! Windows 7 电话激活工具 - Rust 版本
//! 使用 iced GUI 框架重构

mod activation;
mod api;
mod ui;

use iced::{Font, Size};
use ui::App;

// 嵌入微软雅黑字体（从系统读取）
const MSYH_FONT: &[u8] = include_bytes!("C:/Windows/Fonts/msyh.ttc");

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("windows7自动电话激活")
        .window_size(Size::new(300.0, 450.0))
        .resizable(true)
        .font(MSYH_FONT)
        .default_font(Font::with_name("Microsoft YaHei"))
        .run()
}
