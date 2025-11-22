use cursive::theme::{BorderStyle, Color, Palette, PaletteColor, Theme};
use cursive::traits::{Nameable, Resizable, Scrollable};
use cursive::views::{
    Dialog, EditView, LinearLayout, OnEventView, ProgressBar, SelectView, TextView,
};
use cursive::{Cursive, CursiveExt};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::archive::{create_archive_from_paths, extract_archive};

const ZIPPER_ASCII: &str = r#"

--            |\_/|        D\___/\
            (0_0)         (0_o)
           ==(Y)==         (V)
  --------------(u)---(u)----oOo--U--oOo---
__________|_______|_______|_______|_______|___


































  RUSTY ZIPPER
Joshua M. Hanson










@2025

"#;

fn create_rusty_theme() -> Theme {
    let mut palette = Palette::default();

    // Rusty Color Palette
    palette[PaletteColor::Background] = Color::Rgb(20, 20, 20);
    palette[PaletteColor::View] = Color::Rgb(30, 30, 30);
    palette[PaletteColor::Primary] = Color::Rgb(200, 100, 50); // Rust Orange
    palette[PaletteColor::Secondary] = Color::Rgb(150, 150, 150);
    palette[PaletteColor::TitlePrimary] = Color::Rgb(255, 140, 0);
    palette[PaletteColor::Highlight] = Color::Rgb(255, 165, 0);
    palette[PaletteColor::HighlightText] = Color::Rgb(0, 0, 0);

    Theme {
        shadow: true,
        borders: BorderStyle::Simple,
        palette,
    }
}

pub fn run() {
    let mut siv = Cursive::default();

    // Apply Rusty Theme
    siv.set_theme(create_rusty_theme());

    // Add Background Layer
    siv.add_layer(
        TextView::new(ZIPPER_ASCII)
            .style(cursive::theme::Effect::Bold)
            .h_align(cursive::align::HAlign::Center)
            .v_align(cursive::align::VAlign::Center)
            .full_screen(),
    );

    // Add a dummy layer that show_file_list will pop
    siv.add_layer(TextView::new(""));

    // Start with the current directory
    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    show_file_list(&mut siv, &current_dir);

    siv.add_global_callback('q', |s| s.quit());

    siv.run();
}

fn show_file_list(siv: &mut Cursive, dir: &Path) {
    siv.pop_layer();

    let selected_files: Arc<Mutex<HashSet<PathBuf>>> = Arc::new(Mutex::new(HashSet::new()));
    let current_dir = dir.to_path_buf();

    let mut select = SelectView::new();

    fn refresh_select_view(
        select: &mut SelectView<PathBuf>,
        dir: &Path,
        selected: &HashSet<PathBuf>,
    ) {
        select.clear();
        if let Some(parent) = dir.parent() {
            select.add_item("..", parent.to_path_buf());
        }

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = path.file_name().unwrap().to_string_lossy();
                let is_selected = selected.contains(&path);
                let prefix = if is_selected { "[x] " } else { "    " };

                let label = if path.is_dir() {
                    format!("{}{}/", prefix, name)
                } else {
                    format!("{}{}", prefix, name)
                };
                select.add_item(label, path);
            }
        }
    }

    // Initial population
    refresh_select_view(&mut select, &current_dir, &selected_files.lock().unwrap());

    select.set_on_submit(|s, path: &PathBuf| {
        if path.is_dir() {
            show_file_list(s, path);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            match ext {
                "zip" | "tar" | "gz" | "tgz" | "7z" | "iso" => {
                    let path_clone = path.clone();
                    s.add_layer(
                        Dialog::text(format!("Extract {}?", path.display()))
                            .button("Yes", move |s| {
                                s.pop_layer(); // Close confirmation first
                                try_extract(s, path_clone.clone(), None);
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

    let select = select.with_name("file_list").scrollable();

    let selected_files_s = selected_files.clone();
    let selected_files_a = selected_files.clone();
    let selected_files_z = selected_files.clone();
    let selected_files_u = selected_files.clone();
    let selected_files_o = selected_files.clone();

    let current_dir_s = current_dir.clone();
    let current_dir_a = current_dir.clone();
    let current_dir_z = current_dir.clone();
    let current_dir_u = current_dir.clone();
    let current_dir_i = current_dir.clone();
    let current_dir_o = current_dir.clone();

    let events = OnEventView::new(select)
        .on_event('s', move |s| {
            let selected_path = s
                .call_on_name("file_list", |v: &mut SelectView<PathBuf>| {
                    v.selection().map(|p| p.as_ref().clone())
                })
                .flatten();

            if let Some(path) = selected_path {
                if path.file_name().map_or(false, |n| n == "..") {
                    return;
                }

                let mut selected = selected_files_s.lock().unwrap();
                if selected.contains(&path) {
                    selected.remove(&path);
                } else {
                    selected.insert(path);
                }

                // Refresh list
                let mut select = s.find_name::<SelectView<PathBuf>>("file_list").unwrap();
                let id = select.selected_id().unwrap_or(0);
                refresh_select_view(&mut select, &current_dir_s, &selected);
                select.set_selection(id);
            }
        })
        .on_event('a', move |s| {
            let mut selected = selected_files_a.lock().unwrap();

            if let Ok(entries) = fs::read_dir(&current_dir_a) {
                for entry in entries.flatten() {
                    selected.insert(entry.path());
                }
            }

            let mut select = s.find_name::<SelectView<PathBuf>>("file_list").unwrap();
            let id = select.selected_id().unwrap_or(0);
            refresh_select_view(&mut select, &current_dir_a, &selected);
            select.set_selection(id);
        })
        .on_event('z', move |s| {
            let selected = selected_files_z.lock().unwrap();
            let paths: Vec<PathBuf> = if selected.is_empty() {
                // Fallback to currently highlighted item
                s.call_on_name("file_list", |v: &mut SelectView<PathBuf>| {
                    v.selection().map(|p| vec![p.as_ref().clone()])
                })
                .flatten()
                .unwrap_or_default()
            } else {
                selected.iter().cloned().collect()
            };

            if !paths.is_empty() {
                // Filter out ".."
                let valid_paths: Vec<PathBuf> = paths
                    .into_iter()
                    .filter(|p| p.file_name().map_or(true, |n| n != ".."))
                    .collect();
                if !valid_paths.is_empty() {
                    show_zip_dialog(s, &current_dir_z, valid_paths);
                }
            }
        })
        .on_event('u', move |s| {
            let selected = selected_files_u.lock().unwrap();
            let paths: Vec<PathBuf> = if selected.is_empty() {
                // Fallback to currently highlighted item
                s.call_on_name("file_list", |v: &mut SelectView<PathBuf>| {
                    v.selection().map(|p| vec![p.as_ref().clone()])
                })
                .flatten()
                .unwrap_or_default()
            } else {
                selected.iter().cloned().collect()
            };

            // Drop the borrow so we can mutate 's' if needed
            drop(selected);

            batch_unzip(s, paths, &current_dir_u, &selected_files_u);
        })
        .on_event('i', move |s| {
            // Quick Zip: Zip all files in current directory
            let mut paths = Vec::new();
            if let Ok(entries) = fs::read_dir(&current_dir_i) {
                for entry in entries.flatten() {
                    paths.push(entry.path());
                }
            }
            if !paths.is_empty() {
                // Filter out ".."
                let valid_paths: Vec<PathBuf> = paths
                    .into_iter()
                    .filter(|p| p.file_name().map_or(true, |n| n != ".."))
                    .collect();

                if !valid_paths.is_empty() {
                    show_zip_dialog(s, &current_dir_i, valid_paths);
                }
            }
        })
        .on_event('o', move |s| {
            // Quick Unzip: Unzip all archives in current directory
            let mut paths = Vec::new();
            if let Ok(entries) = fs::read_dir(&current_dir_o) {
                for entry in entries.flatten() {
                    paths.push(entry.path());
                }
            }
            batch_unzip(s, paths, &current_dir_o, &selected_files_o);
        })
        .on_event('h', |s| {
            s.add_layer(
                Dialog::info(
                    "TUI Controls:\n\
                    ----------------\n\
                    ↑ / ↓ : Navigate file list\n\
                    Enter : Enter directory / Unzip single file\n\
                    s     : Toggle selection\n\
                    a     : Select all files in directory\n\
                    z     : Zip selected files (or highlighted)\n\
                    u     : Unzip selected archives (or highlighted)\n\
                    i     : Quick Zip (all files in directory)\n\
                    o     : Quick Unzip (all archives in directory)\n\
                    q     : Quit\n\
                    h     : Show this help message\n\n\
                    CLI Usage:\n\
                    ----------------\n\
                    Run with --help in terminal for CLI options.\n\
                    Supported formats: zip, 7z, iso (extract), tar, tar.gz\n\
                    Example: rusty-zipper --cli --zip --output my.zip",
                )
                .title("Help"),
            );
        });
    siv.add_layer(
        Dialog::around(events)
            .title(format!("Directory: {}", dir.display()))
            .button("Quit", |s| s.quit()),
    );
}

fn batch_unzip(
    s: &mut Cursive,
    paths: Vec<PathBuf>,
    current_dir: &Path,
    selected_files: &Arc<Mutex<HashSet<PathBuf>>>,
) {
    if paths.is_empty() {
        return;
    }

    let total_files = paths.len();
    let cb_sink = s.cb_sink().clone();
    let current_dir = current_dir.to_path_buf();
    let selected_files = selected_files.clone();

    // Create progress dialog
    s.add_layer(
        Dialog::around(
            LinearLayout::vertical()
                .child(TextView::new("Extracting...").with_name("progress_text"))
                .child(
                    ProgressBar::new()
                        .range(0, total_files)
                        .with_name("progress_bar"),
                ),
        )
        .title("Batch Extraction"),
    );

    thread::spawn(move || {
        let mut success_count = 0;
        let mut errors: Vec<String> = Vec::new();

        for (i, path) in paths.iter().enumerate() {
            // Update progress
            let msg = format!("Extracting {}/{}...", i + 1, total_files);
            cb_sink
                .send(Box::new(move |s| {
                    s.call_on_name("progress_text", |v: &mut TextView| {
                        v.set_content(msg);
                    });
                    s.call_on_name("progress_bar", |v: &mut ProgressBar| {
                        v.set_value(i);
                    });
                }))
                .unwrap();

            if path.file_name().map_or(false, |n| n == "..") {
                continue;
            }

            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                match ext {
                    "zip" | "tar" | "gz" | "tgz" | "7z" | "iso" => {
                        match extract_archive(path, None) {
                            Ok(_) => success_count += 1,
                            Err(e) => errors.push(format!("{}: {}", path.display(), e)),
                        }
                    }
                    _ => {}
                }
            }
        }

        // Final update
        cb_sink
            .send(Box::new(move |s| {
                s.pop_layer(); // Remove progress dialog

                let mut msg = format!("Extracted {} archives.", success_count);
                if !errors.is_empty() {
                    msg.push_str("\n\nErrors:\n");
                    for err in errors {
                        msg.push_str(&format!("- {}\n", err));
                    }
                }
                s.add_layer(Dialog::info(msg));

                // Refresh list
                let mut select = s.find_name::<SelectView<PathBuf>>("file_list").unwrap();
                let id = select.selected_id().unwrap_or(0);
                let selected = selected_files.lock().unwrap();

                select.clear();
                if let Some(parent) = current_dir.parent() {
                    select.add_item("..", parent.to_path_buf());
                }

                if let Ok(entries) = fs::read_dir(&current_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        let name = path.file_name().unwrap().to_string_lossy();
                        let is_selected = selected.contains(&path);
                        let prefix = if is_selected { "[x] " } else { "    " };

                        let label = if path.is_dir() {
                            format!("{}{}/", prefix, name)
                        } else {
                            format!("{}{}", prefix, name)
                        };
                        select.add_item(label, path);
                    }
                }
                select.set_selection(id);
            }))
            .unwrap();
    });
}

fn show_zip_dialog(s: &mut Cursive, base_dir: &Path, paths: Vec<PathBuf>) {
    let default_name = "rusty-zipped.zip";
    let base_dir = base_dir.to_path_buf();

    let help_text = "Supported formats:\n\
                     - .zip (Standard compression)\n\
                     - .tar (No compression)\n\
                     - .tar.gz / .tgz (Gzip compression)";

    let base_dir_clone = base_dir.clone();
    let paths_clone = paths.clone();

    let dialog_content = LinearLayout::vertical()
        .child(
            EditView::new()
                .content(default_name)
                .on_submit(move |s, name| {
                    // Handle Enter key
                    perform_zip(s, &base_dir_clone, &paths_clone, name);
                })
                .with_name("zip_filename")
                .fixed_width(30),
        )
        .child(TextView::new("\n").fixed_height(1))
        .child(TextView::new(help_text));

    s.add_layer(
        OnEventView::new(
            Dialog::around(dialog_content)
                .title("Enter archive filename")
                .button("Zip", move |s| {
                    let name = s
                        .call_on_name("zip_filename", |v: &mut EditView| v.get_content())
                        .unwrap();
                    perform_zip(s, &base_dir, &paths, &name);
                })
                .button("Cancel", |s| {
                    s.pop_layer();
                }),
        )
        .on_event(cursive::event::Key::Esc, |s| {
            s.pop_layer();
        }),
    );
}

fn perform_zip(s: &mut Cursive, base_dir: &Path, paths: &[PathBuf], name: &str) {
    // Determine format from name
    let format = if name.ends_with(".tar.gz") {
        "tar.gz"
    } else if name.ends_with(".tgz") {
        "tgz"
    } else if name.ends_with(".tar") {
        "tar"
    } else {
        "zip"
    };

    s.pop_layer(); // Pop the input dialog first
    match create_archive_from_paths(base_dir, paths, name, format) {
        Ok(_) => s.add_layer(Dialog::info("Archive created successfully!")),
        Err(e) => s.add_layer(Dialog::info(format!("Error: {}", e))),
    }
}

fn try_extract(s: &mut Cursive, path: PathBuf, password: Option<String>) {
    crate::archive::log_debug(&format!("TUI try_extract: path={:?}", path));
    match extract_archive(&path, password.as_deref()) {
        Ok(_) => {
            crate::archive::log_debug("TUI try_extract: success");
            s.add_layer(Dialog::info("Extraction successful!"))
        }
        Err(e) => {
            crate::archive::log_debug(&format!("TUI try_extract: failed: {:?}", e));
            let path_clone = path.clone();
            s.add_layer(
                Dialog::text(format!("Extraction failed: {}\nRetry with password?", e))
                    .button("Yes", move |s| {
                        s.pop_layer();
                        show_password_dialog(s, path_clone.clone());
                    })
                    .button("No", |s| {
                        s.pop_layer();
                    }),
            );
        }
    }
}

fn show_password_dialog(s: &mut Cursive, path: PathBuf) {
    let path_clone = path.clone();
    s.add_layer(
        Dialog::new()
            .title("Enter Password")
            .content(
                EditView::new()
                    .on_submit(move |s, pwd| {
                        s.pop_layer();
                        try_extract(s, path.clone(), Some(pwd.to_string()));
                    })
                    .with_name("password")
                    .fixed_width(20),
            )
            .button("Ok", move |s| {
                let pwd = s
                    .call_on_name("password", |v: &mut EditView| v.get_content())
                    .unwrap();
                s.pop_layer();
                try_extract(s, path_clone.clone(), Some(pwd.to_string()));
            })
            .button("Cancel", |s| {
                s.pop_layer();
            }),
    );
}
