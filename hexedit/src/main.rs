// due to a lack of understanding of Rust, I used Gemini

#![allow(non_snake_case)]
use dioxus::prelude::*;
use rfd::FileDialog;

fn main() {
    launch(App);
}

#[component]
fn ByteCell(idx: usize, byte: u8, is_selected: bool, selected_idx: Signal<Option<usize>>) -> Element {
    rsx! {
        td {
            class: if is_selected { "selected" } else { "" },
            onclick: move |_| selected_idx.set(Some(idx)),
            "{byte:02X}"
        }
    }
}
fn to_ascii_string(chunk:&[u8])->String{
    chunk.iter()
        .map(|&b|{
            if ('a' as u8..='z' as u8).contains(&b) 
            || ('A' as u8..='Z' as u8).contains(&b)
            || ('0' as u8..='9' as u8).contains(&b)
            {b as char} else {'.'}
        })
        .collect()
}
fn App() -> Element {
    // 상수 정의
    const ROW_HEIGHT: f64 = 24.0;
    const VISIBLE_ROWS: usize = 40;

    // scroll data
    let mut file_content = use_signal(|| Vec::<u8>::new());
    let mut file_path = use_signal(|| String::from("Open File..."));
    let mut dark_mode = use_signal(|| false); // true면 다크모드
    let mut selected_idx = use_signal(|| None::<usize>);
    let mut scroll_top = use_signal(|| 0.0);
    
    let mut input_text = use_signal(|| String::new());

    let data = file_content.read();
    let total_len = data.len();
    
    let total_rows = (total_len as f64 / 16.0).ceil() as usize;
    let total_height = total_rows as f64 * ROW_HEIGHT;

    let max_start_row=total_rows.saturating_sub(VISIBLE_ROWS);
    let start_row_ = (*scroll_top.read() / ROW_HEIGHT).floor() as usize;
    let start_row = start_row_.min(max_start_row);
    let start_idx = start_row * 16;
    let end_idx = (start_idx + VISIBLE_ROWS * 16).min(total_len);

    let visible_chunk = if start_idx < total_len {
        &data[start_idx..end_idx]
    } else {
        &[]
    };

    let offset_y = start_row as f64 * ROW_HEIGHT;
    
    let current_sel = *selected_idx.read();

    let base_css = r#"
        :root { --bg: #ffffff; --text: #000000; --accent: #3498db; --border: #ccc; --hover: #f0f0f0; }
        .dark-theme { --bg: #1e1e1e; --text: #d4d4d4; --accent: #9b59b6; --border: #444; --hover: #333; }
        
        body { 
            background-color: var(--bg); color: var(--text); 
            font-family: 'Consolas', monospace; 
            transition: background 0.2s, color 0.2s;
            margin: 0; padding: 20px;
        }

        .scroll-container {
            border: 1px solid var(--border);
            width: 100%; height: 600px;
            overflow-y: auto; position: relative;
            background-color: var(--bg);
        }

        .hex-table {
            width: 100%; border-collapse: collapse; table-layout: fixed;
            font-size: 14px;
        }

        .hex-table td {
            height: 24px; box-sizing: border-box; /* 높이 고정 필수 */
            border-right: 1px solid var(--border);
            padding: 0 4px;
            vertical-align: middle;
            cursor: pointer;
        }
        
        .col-offset { width: 80px; color: #007acc; text-align: right; border-right: 2px solid var(--border) !important; background: var(--bg);}
        .col-ascii { width: 160px; color: #176c3aff; border-left: 2px solid var(--border) !important; overflow:hidden; white-space:pre;}
        
        .hex-table tr:hover { background-color: var(--hover); }
        .selected { background-color: var(--accent) !important; color: white !important; font-weight: bold; }
        
        button { padding: 5px 15px; margin: 5px; cursor: pointer; }
        .info-panel { margin-top: 10px; padding: 10px; border: 1px solid var(--border); background: var(--hover); }
    "#;

    rsx! {
        style { "{base_css}" }

        div { 
            class: if *dark_mode.read() { "dark-theme" } else { "" },
            div {
                h1 { "Ugly Dioxus Hex Editor" }
                div { style: "margin-bottom: 10px;",
                    button { onclick: move |_| {
                        let file = FileDialog::new().pick_file();
                        if let Some(path) = file {
                            selected_idx.set(None);
                            file_path.set(path.display().to_string());
                            if let Ok(content) = std::fs::read(path) {
                                file_content.set(content);
                            }
                        }
                    }, "📂 Open File" }
                    //toggle : bit inversion
                    button { onclick: move |_| dark_mode.toggle(), 
                        if *dark_mode.read() { "🌙 Dark Mode" } else { "☀️ Light Mode" } 
                    }
                    span { style: "margin-left: 10px;", "{file_path}" }
                }
            }

            div {
                class: "scroll-container",
                onscroll: move |evt| scroll_top.set(evt.data.scroll_top()),
                
                div { style: "height: {total_height}px; width: 1px; position: absolute; top: 0; left: 0; z-index: -1;" }
                
                div {
                    style: "position: absolute; top: 0; left: 0; width: 100%; transform: translateY({offset_y}px);",
                    
                    table { class: "hex-table",
                        tbody {
                            for (i, chunk) in visible_chunk.chunks(16).enumerate() {
                                tr {
                                    // 1. 오프셋 컬럼
                                    td { class: "col-offset", "{ (start_row + i) * 16 :04X}" }
                                    
                                    {
                                        let real_row = start_row + i;
                                        let padding = 16 - chunk.len(); // 빈 칸 개수 계산
                                        
                                        rsx! {
                                            for (col, &byte) in chunk.iter().enumerate() {
                                                ByteCell {
                                                    idx: real_row * 16 + col,
                                                    byte: byte,
                                                    is_selected: current_sel == Some(real_row * 16 + col),
                                                    selected_idx: selected_idx
                                                }
                                            }
                                            for _ in 0..padding {
                                                td { style: "cursor: default;", "" } // 빈 셀
                                            }
                                        }
                                    }
                                    {
                                        //UTF-8
                                        //let chunk_str=String::from_utf8_lossy(chunk);
                                        rsx! {td { class: "col-ascii", "{to_ascii_string(chunk)}"}}
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(idx) = current_sel {
                if let Some(&val) = data.get(idx) {
                    div { class: "info-panel",
                        strong { "Selected Byte Info: " }
                        "Offset: 0x{idx:04X} | Hex: 0x{val:02X} | Dec: {val} | Bin: {val:08b}"
                    }
                }
            }

            div { style: "margin-top: 20px; border-top: 1px solid #ccc; padding-top: 10px;",
                h3 { "Dummy Input Test" }
                input { 
                    style: "padding: 5px; width: 300px;",
                    placeholder: "Type here...",
                    oninput: move |evt| input_text.set(evt.value())
                }
                div { style: "margin-top: 5px; font-family: monospace;",
                    for byte in input_text.read().as_bytes() {
                        span { style: "margin-right: 5px;", "{byte:02X}" }
                    }
                }
            }
        }
    }
}
