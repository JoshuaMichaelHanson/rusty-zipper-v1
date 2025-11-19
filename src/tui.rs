use cursive::views::{Dialog, EditView, OnEventView, SelectView};
use cursive::traits::*;
use cursive::{Cursive, CursiveExt};
use std::fs;
use std::path::{Path, PathBuf};

use crate::{extract_archive, zip_directory};

pub fn run() {
    let mut siv = Cursive::default();

    // Start with the current directory
    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    show_file_list(&mut siv, &current_dir);

    siv.add_global_callback('q', |s| s.quit());

    siv.run();
}

fn show_file_list(siv: &mut Cursive, dir: &Path) {
    siv.pop_layer();

    let mut select = SelectView::new();
    select.set_on_submit(|s, path: &PathBuf| {
        if path.is_dir() {
            show_file_list(s, path);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            match ext {
                "zip" | "tar" | "gz" | "tgz" => {
                    let path_clone = path.clone();
                    s.add_layer(
                        Dialog::text(format!("Extract {}?", path.display()))
                            .button("Yes", move |s| {
                                match extract_archive(&path_clone) {
                                    Ok(_) => s.add_layer(Dialog::info("Extraction successful!")),
                                    Err(e) => s.add_layer(Dialog::info(format!("Error: {}", e))),
                                }
                            })
                            .button("No", |s| {
                                s.pop_layer();
                            }),
                    );
                }
                _ => {}
            }
        }
    });

    // Add ".." entry to go up
    if let Some(parent) = dir.parent() {
        select.add_item("..", parent.to_path_buf());
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy();
            let label = if path.is_dir() {
                format!("{}/", name)
            } else {
                name.to_string()
            };
            select.add_item(label, path);
        }
    }

    let select = select.with_name("file_list").scrollable();

    let events = OnEventView::new(select)
        .on_event('z', |s| {
            let path = s.call_on_name("file_list", |v: &mut SelectView<PathBuf>| {
                v.selection().map(|p| p.as_ref().clone())
            }).flatten();

            if let Some(path) = path {
                 show_zip_dialog(s, &path);
            }
        });

    siv.add_layer(
        Dialog::around(events)
            .title(format!("Directory: {}", dir.display()))
            .button("Quit", |s| s.quit()),
    );
}

fn show_zip_dialog(s: &mut Cursive, path: &Path) {
    let path_clone = path.to_path_buf();
    let default_name = if let Some(stem) = path.file_stem() {
        format!("{}.zip", stem.to_string_lossy())
    } else {
        "archive.zip".to_string()
    };

    s.add_layer(
        Dialog::new()
            .title("Enter zip filename")
            .content(
                EditView::new()
                    .content(default_name)
                    .with_name("zip_filename")
                    .fixed_width(20),
            )
            .button("Zip", move |s| {
                let name = s
                    .call_on_name("zip_filename", |v: &mut EditView| v.get_content())
                    .unwrap();
                
                match zip_directory(&path_clone, &name) {
                     Ok(_) => s.add_layer(Dialog::info("Zip successful!")),
                     Err(e) => s.add_layer(Dialog::info(format!("Error: {}", e))),
                }
                s.pop_layer();
            })
            .button("Cancel", |s| {
                s.pop_layer();
            }),
    );
}
