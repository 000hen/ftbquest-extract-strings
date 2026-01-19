use std::{
    collections::HashMap,
    env,
    fs::{self, File, read_dir},
    io::Write,
    path::Path,
    process,
};

use rand::RngCore;

fn main() {
    let args = env::args().collect::<Vec<String>>();
    if args.len() != 2 {
        eprintln!("Usage: {} <path of ftbquest>", args[0]);
        process::exit(1);
    }

    let ftbquest_path = &args[1];
    println!("Processing FTBQuest file at path: {}", ftbquest_path);

    // get all snbt files
    let snbt_files = match get_snbt_files(ftbquest_path) {
        Ok(files) => files,
        Err(e) => {
            eprintln!("Error retrieving SNBT files: {}", e);
            process::exit(1);
        }
    };

    println!("Found {} SNBT files:", snbt_files.len());

    // Map from random key to original text
    let mut lang_map: HashMap<String, String> = HashMap::new();

    for file_path in &snbt_files {
        println!("\nProcessing: {}", file_path);

        let content = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("  Cannot read file: {}", e);
                continue;
            }
        };

        // Replace texts with random keys and collect translations
        let new_content = process_snbt_content(&content, &mut lang_map);

        // Write back the modified content
        if let Err(e) = fs::write(file_path, &new_content) {
            eprintln!("  Cannot write file: {}", e);
            continue;
        }

        println!("  Updated file with {} keys so far", lang_map.len());
    }

    // Write lang.json
    let lang_json_path = Path::new(ftbquest_path).join("lang.json");
    match write_lang_json(&lang_json_path, &lang_map) {
        Ok(_) => println!(
            "\nWrote lang.json with {} entries to {:?}",
            lang_map.len(),
            lang_json_path
        ),
        Err(e) => eprintln!("\nFailed to write lang.json: {}", e),
    }

    println!("\n=== Summary ===");
    println!("Total translation keys: {}", lang_map.len());
}

fn get_snbt_files(path: &str) -> Result<Vec<String>, String> {
    let path = Path::new(path);
    let mut snbt_files = Vec::new();
    collect_snbt_files_recursive(path, &mut snbt_files)?;
    Ok(snbt_files)
}

fn collect_snbt_files_recursive(path: &Path, files: &mut Vec<String>) -> Result<(), String> {
    let dirs = read_dir(path).map_err(|e| format!("Cannot read dir {:?}: {}", path, e))?;

    for entry in dirs {
        let entry = entry.map_err(|e| e.to_string())?;
        let entry_path = entry.path();

        if entry_path.is_dir() {
            collect_snbt_files_recursive(&entry_path, files)?;
        } else if let Some(ext) = entry_path.extension() {
            if ext == "snbt" {
                files.push(entry_path.to_string_lossy().to_string());
            }
        }
    }

    Ok(())
}

/// Process SNBT content, replacing title/subtitle/description with random keys
fn process_snbt_content(content: &str, lang_map: &mut HashMap<String, String>) -> String {
    let mut result = content.to_string();

    // Process single-line title fields: title: "..."
    result = replace_field_values(&result, "title", lang_map);

    // Process single-line subtitle fields: subtitle: "..."
    result = replace_field_values(&result, "subtitle", lang_map);

    // Process description arrays
    result = replace_description_arrays(&result, lang_map);

    result
}

/// Replace single-value string fields like title: "..." or subtitle: "..."
fn replace_field_values(
    content: &str,
    field_name: &str,
    lang_map: &mut HashMap<String, String>,
) -> String {
    let mut result = String::new();
    let mut chars = content.chars().peekable();

    while let Some(c) = chars.next() {
        result.push(c);

        // Look for field_name followed by colon
        if result.ends_with(field_name) {
            // Check if followed by : and optional whitespace and "
            let mut lookahead = String::new();
            let mut found_colon = false;
            let mut found_quote = false;

            // Collect characters to check pattern
            while let Some(&next_c) = chars.peek() {
                if next_c == ':' {
                    found_colon = true;
                    lookahead.push(chars.next().unwrap());
                } else if next_c.is_whitespace() && found_colon {
                    lookahead.push(chars.next().unwrap());
                } else if next_c == '"' && found_colon {
                    found_quote = true;
                    lookahead.push(chars.next().unwrap());
                    break;
                } else {
                    break;
                }
            }

            if found_colon && found_quote {
                // Extract the string value
                let mut value = String::new();
                let mut escaped = false;

                while let Some(next_c) = chars.next() {
                    if escaped {
                        value.push(next_c);
                        escaped = false;
                    } else if next_c == '\\' {
                        value.push(next_c);
                        escaped = true;
                    } else if next_c == '"' {
                        // End of string - check if it already looks like a key
                        if value.starts_with('{') && value.ends_with('}') {
                            // Already a key, don't replace
                            result.push_str(&lookahead);
                            result.push_str(&value);
                            result.push('"');
                        } else if !value.is_empty() {
                            // Generate a random key and replace
                            let random_key = key_gen();
                            let key_placeholder = format!("{{{}}}", random_key);
                            lang_map.insert(random_key, value);
                            result.push_str(&lookahead);
                            result.push_str(&key_placeholder);
                            result.push('"');
                        } else {
                            // Empty string, keep as is
                            result.push_str(&lookahead);
                            result.push('"');
                        }
                        break;
                    } else {
                        value.push(next_c);
                    }
                }
            } else {
                result.push_str(&lookahead);
            }
        }
    }

    result
}

/// Replace description arrays with keys for each line
fn replace_description_arrays(content: &str, lang_map: &mut HashMap<String, String>) -> String {
    let mut result = String::new();
    let mut chars = content.chars().peekable();

    while let Some(c) = chars.next() {
        result.push(c);

        // Look for "description:" followed by optional whitespace and "["
        if result.ends_with("description") {
            let mut lookahead = String::new();
            let mut found_colon = false;
            let mut found_bracket = false;

            while let Some(&next_c) = chars.peek() {
                if next_c == ':' && !found_colon {
                    found_colon = true;
                    lookahead.push(chars.next().unwrap());
                } else if next_c.is_whitespace() && found_colon {
                    lookahead.push(chars.next().unwrap());
                } else if next_c == '[' && found_colon {
                    found_bracket = true;
                    lookahead.push(chars.next().unwrap());
                    break;
                } else {
                    break;
                }
            }

            if found_colon && found_bracket {
                result.push_str(&lookahead);

                // Now process each string in the array until we hit ]
                let mut in_string = false;
                let mut current_string = String::new();
                let mut escaped = false;
                let mut array_content = String::new();

                while let Some(next_c) = chars.next() {
                    if !in_string {
                        if next_c == '"' {
                            in_string = true;
                            current_string.clear();
                            array_content.push(next_c);
                        } else if next_c == ']' {
                            result.push_str(&array_content);
                            result.push(']');
                            break;
                        } else {
                            array_content.push(next_c);
                        }
                    } else {
                        if escaped {
                            current_string.push(next_c);
                            escaped = false;
                        } else if next_c == '\\' {
                            current_string.push(next_c);
                            escaped = true;
                        } else if next_c == '"' {
                            // End of string in array
                            in_string = false;

                            if current_string.starts_with('{') && current_string.ends_with('}') {
                                // Already a key
                                array_content.push_str(&current_string);
                                array_content.push('"');
                            } else if !current_string.is_empty() {
                                let random_key = key_gen();
                                let key_placeholder = format!("{{{}}}", random_key);
                                lang_map.insert(random_key, current_string.clone());
                                array_content.push_str(&key_placeholder);
                                array_content.push('"');
                            } else {
                                // Empty string - keep as is
                                array_content.push('"');
                            }
                        } else {
                            current_string.push(next_c);
                        }
                    }
                }
            } else {
                result.push_str(&lookahead);
            }
        }
    }

    result
}

/// Write the lang.json file
fn write_lang_json(path: &Path, lang_map: &HashMap<String, String>) -> Result<(), String> {
    let mut file = File::create(path).map_err(|e| e.to_string())?;

    // Write JSON manually to preserve order and formatting
    writeln!(file, "{{").map_err(|e| e.to_string())?;

    let mut entries: Vec<_> = lang_map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));

    for (i, (key, value)) in entries.iter().enumerate() {
        let escaped_value = value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t");

        let comma = if i < entries.len() - 1 { "," } else { "" };
        writeln!(file, "  \"{}\": \"{}\"{}", key, escaped_value, comma)
            .map_err(|e| e.to_string())?;
    }

    writeln!(file, "}}").map_err(|e| e.to_string())?;

    Ok(())
}

fn key_gen() -> String {
    const BYTE_LEN: usize = 16;
    let mut bytes = [0u8; BYTE_LEN];

    rand::rng().fill_bytes(&mut bytes);
    let hex_string = hex::encode(&bytes);
    hex_string
}
