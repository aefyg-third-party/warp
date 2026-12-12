use super::chord_key;

// macOS virtual key codes (kVK_ANSI_*).
const KEY_C: u16 = 0x08;
const KEY_V: u16 = 0x09;
const BRACKET_RIGHT: u16 = 0x1e;
const BRACKET_LEFT: u16 = 0x21;

#[test]
fn russian_layout_chords_resolve_to_the_latin_binding_key() {
    // On a Russian layout the C and V keys report "с" / "м", but the bindings are `cmd-c` /
    // `cmd-v` / `cmd-shift-C`.
    assert_eq!(chord_key("м", KEY_V, true, false), "v");
    assert_eq!(chord_key("с", KEY_C, true, false), "c");
    assert_eq!(chord_key("С", KEY_C, true, true), "C");
}

#[test]
fn russian_layout_bracket_chords_resolve_to_the_latin_binding_key() {
    // The [ and ] keys report "Х" / "Ъ" with shift, but tab navigation is bound to
    // `shift-cmd-{` / `shift-cmd-}`.
    assert_eq!(chord_key("Х", BRACKET_LEFT, true, true), "{");
    assert_eq!(chord_key("Ъ", BRACKET_RIGHT, true, true), "}");
    assert_eq!(chord_key("х", BRACKET_LEFT, true, false), "[");
}

#[test]
fn non_latin_layout_typed_text_is_not_rewritten() {
    // Without Cmd or Ctrl the layout character must reach the input untouched.
    assert_eq!(chord_key("м", KEY_V, false, false), "м");
    assert_eq!(chord_key("Ъ", BRACKET_RIGHT, false, true), "Ъ");
}

#[test]
fn latin_layout_chords_are_unchanged() {
    // Dvorak puts "j" on the physical C position; ASCII keys keep their meaning.
    assert_eq!(chord_key("j", KEY_C, true, false), "j");
    assert_eq!(chord_key("}", BRACKET_RIGHT, true, true), "}");
}
