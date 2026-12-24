//! The engine of PixelQuest Studio: projects, the game itself, scripts, art, sound and the sample games.
//! The editor (src/editor) and the program (src/main.rs) are built on top of it. Two parts compile
//! with less memory than one, and a change in the editor doesn't compile the engine again.

pub mod actions;
pub mod anim;
#[cfg(not(target_os = "emscripten"))]
pub mod apk;
pub mod api_docs;
pub mod art;
pub mod art_adv;
pub mod audio;
pub mod behaviors;
pub mod blend;
pub mod build;
pub mod exe_build;
pub mod filedlg;
pub mod game;
pub mod gear;
pub mod gfx;
pub mod height;
pub mod instruments;
pub mod items;
pub mod cards;
pub mod js;
pub use js::blocks;
pub mod upgrade;
pub mod links;
pub mod lua_to_js;
pub mod media;
pub mod pack;
pub mod project;
pub mod sample;
pub mod sample_adv;
pub mod sample_winter;
pub mod screens;
#[cfg(not(target_os = "emscripten"))]
pub mod web_export;
pub mod script;
#[cfg(not(target_os = "emscripten"))]
pub mod sign;
pub mod story;
pub mod winter_music;
