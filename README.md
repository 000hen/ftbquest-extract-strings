# FTBQuest Extract Keys

> [!NOTE]
> This is built with an AI Agent. I cannot promise the safety of this project. Use it at your own risk.

A Rust tool to extract translatable text from FTBQuests SNBT files and replace them with translation keys.

## Features

- Recursively scans all `.snbt` files in a directory
- Extracts `title`, `subtitle`, and `description` fields
- Replaces original text with random translation keys in format `{<random_id>}`
- Generates a `lang.json` file mapping keys to original text
- Skips already-replaced keys (idempotent operation)

## Installation

```bash
cargo build --release
```

## Usage

```bash
cargo run -- <path_to_ftbquest_folder>
```

Or after building:

```bash
./target/release/ftbquest-extract-keys <path_to_ftbquest_folder>
```

### Example

```bash
cargo run -- D:\servers\config\ftbquests
```

This will:

1. Scan all `.snbt` files in the specified directory
2. Replace text content with translation keys
3. Generate `lang.json` in the same directory

### Before

```snbt
{
    title: "Diode"
    subtitle: "Power Management"
    description: [
        "The Diode accepts energy inputs from 5 sides."
        "Its main purpose is to limit Amperage."
    ]
}
```

### After

```snbt
{
    title: "{a1b2c3d4e5f6789012345678901234567}"
    subtitle: "{b2c3d4e5f67890123456789012345678a}"
    description: [
        "{c3d4e5f6789012345678901234567890ab}"
        "{d4e5f67890123456789012345678901abc}"
    ]
}
```

### Generated lang.json

```json
{
  "a1b2c3d4e5f6789012345678901234567": "Diode",
  "b2c3d4e5f67890123456789012345678a": "Power Management",
  "c3d4e5f6789012345678901234567890ab": "The Diode accepts energy inputs from 5 sides.",
  "d4e5f67890123456789012345678901abc": "Its main purpose is to limit Amperage."
}
```

## License

This project is licensed under the terms of the LICENSE file provided in the repository.
