use chrono::Utc;
use std::collections::HashMap;

/// Ink ribbon half selected by the mechanical ribbon lever.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InkColor {
    #[default]
    Black,
    Red,
}

impl InkColor {
    pub fn toggle(self) -> Self {
        match self {
            Self::Black => Self::Red,
            Self::Red => Self::Black,
        }
    }
}

/// A single character stamped onto the paper sheet with subtle mechanical character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyledChar {
    pub ch: char,
    pub ink: InkColor,
    /// Vertical baseline micro-offset in tenths of a point (-6..=6) simulating typebar play.
    pub jitter_y: i8,
    /// Ink saturation (215..=255) simulating natural ribbon wear.
    pub ink_alpha: u8,
}

impl StyledChar {
    /// Creates a stamped character with deterministic mechanical variation based on position.
    pub fn stamp(ch: char, ink: InkColor, position_seed: usize) -> Self {
        // Simple LCG mix for subtle, repeatable vintage press variation without RNG overhead.
        let hash = (position_seed as u64)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(ch as u64);
        let jitter = (((hash >> 16) % 7) as i8) - 3; // -3..=3 tenths of a px
        let alpha = 224 + (((hash >> 24) % 32) as u8); // 224..=255
        Self {
            ch,
            ink,
            jitter_y: jitter,
            ink_alpha: alpha,
        }
    }
}

/// Identifier for physical keys on the vintage typewriter keybed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyId {
    Char(char),
    Space,
    Backspace,
    Enter,
    Tab,
    LeftShift,
    RightShift,
}

/// Visual layout definition for a single keycap on the staggered keybed.
#[derive(Debug, Clone, Copy)]
pub struct KeyDef {
    pub id: KeyId,
    pub primary: &'static str,
    pub secondary: Option<&'static str>,
    pub output: Option<(char, char)>,
    pub row: u8,
    pub col_offset: f32,
    pub width_units: f32,
    pub typebar_index: Option<usize>,
}

/// Physical 4-row staggered vintage typewriter key layout (Adler/Erika inspired).
pub const KEYBOARD_LAYOUT: &[KeyDef] = &[
    // Row 0: Numerals & Backspace (no "1" on ultra-old machines? Keep 1..0 for practical notes!)
    KeyDef { id: KeyId::Char('1'), primary: "1", secondary: Some("!"), output: Some(('1', '!')), row: 0, col_offset: 0.0, width_units: 1.0, typebar_index: Some(0) },
    KeyDef { id: KeyId::Char('2'), primary: "2", secondary: Some("@"), output: Some(('2', '@')), row: 0, col_offset: 1.0, width_units: 1.0, typebar_index: Some(1) },
    KeyDef { id: KeyId::Char('3'), primary: "3", secondary: Some("#"), output: Some(('3', '#')), row: 0, col_offset: 2.0, width_units: 1.0, typebar_index: Some(2) },
    KeyDef { id: KeyId::Char('4'), primary: "4", secondary: Some("$"), output: Some(('4', '$')), row: 0, col_offset: 3.0, width_units: 1.0, typebar_index: Some(3) },
    KeyDef { id: KeyId::Char('5'), primary: "5", secondary: Some("%"), output: Some(('5', '%')), row: 0, col_offset: 4.0, width_units: 1.0, typebar_index: Some(4) },
    KeyDef { id: KeyId::Char('6'), primary: "6", secondary: Some("^"), output: Some(('6', '^')), row: 0, col_offset: 5.0, width_units: 1.0, typebar_index: Some(5) },
    KeyDef { id: KeyId::Char('7'), primary: "7", secondary: Some("&"), output: Some(('7', '&')), row: 0, col_offset: 6.0, width_units: 1.0, typebar_index: Some(6) },
    KeyDef { id: KeyId::Char('8'), primary: "8", secondary: Some("*"), output: Some(('8', '*')), row: 0, col_offset: 7.0, width_units: 1.0, typebar_index: Some(7) },
    KeyDef { id: KeyId::Char('9'), primary: "9", secondary: Some("("), output: Some(('9', '(')), row: 0, col_offset: 8.0, width_units: 1.0, typebar_index: Some(8) },
    KeyDef { id: KeyId::Char('0'), primary: "0", secondary: Some(")"), output: Some(('0', ')')), row: 0, col_offset: 9.0, width_units: 1.0, typebar_index: Some(9) },
    KeyDef { id: KeyId::Char('-'), primary: "-", secondary: Some("_"), output: Some(('-', '_')), row: 0, col_offset: 10.0, width_units: 1.0, typebar_index: Some(10) },
    KeyDef { id: KeyId::Backspace, primary: "BACK", secondary: None, output: None, row: 0, col_offset: 11.15, width_units: 1.4, typebar_index: None },

    // Row 1: Top QWERTY + Return
    KeyDef { id: KeyId::Char('q'), primary: "Q", secondary: None, output: Some(('q', 'Q')), row: 1, col_offset: 0.35, width_units: 1.0, typebar_index: Some(11) },
    KeyDef { id: KeyId::Char('w'), primary: "W", secondary: None, output: Some(('w', 'W')), row: 1, col_offset: 1.35, width_units: 1.0, typebar_index: Some(12) },
    KeyDef { id: KeyId::Char('e'), primary: "E", secondary: None, output: Some(('e', 'E')), row: 1, col_offset: 2.35, width_units: 1.0, typebar_index: Some(13) },
    KeyDef { id: KeyId::Char('r'), primary: "R", secondary: None, output: Some(('r', 'R')), row: 1, col_offset: 3.35, width_units: 1.0, typebar_index: Some(14) },
    KeyDef { id: KeyId::Char('t'), primary: "T", secondary: None, output: Some(('t', 'T')), row: 1, col_offset: 4.35, width_units: 1.0, typebar_index: Some(15) },
    KeyDef { id: KeyId::Char('y'), primary: "Y", secondary: None, output: Some(('y', 'Y')), row: 1, col_offset: 5.35, width_units: 1.0, typebar_index: Some(16) },
    KeyDef { id: KeyId::Char('u'), primary: "U", secondary: None, output: Some(('u', 'U')), row: 1, col_offset: 6.35, width_units: 1.0, typebar_index: Some(17) },
    KeyDef { id: KeyId::Char('i'), primary: "I", secondary: None, output: Some(('i', 'I')), row: 1, col_offset: 7.35, width_units: 1.0, typebar_index: Some(18) },
    KeyDef { id: KeyId::Char('o'), primary: "O", secondary: None, output: Some(('o', 'O')), row: 1, col_offset: 8.35, width_units: 1.0, typebar_index: Some(19) },
    KeyDef { id: KeyId::Char('p'), primary: "P", secondary: None, output: Some(('p', 'P')), row: 1, col_offset: 9.35, width_units: 1.0, typebar_index: Some(20) },
    KeyDef { id: KeyId::Enter, primary: "RET", secondary: None, output: None, row: 1, col_offset: 10.6, width_units: 1.65, typebar_index: None },

    // Row 2: Home Row
    KeyDef { id: KeyId::Char('a'), primary: "A", secondary: None, output: Some(('a', 'A')), row: 2, col_offset: 0.7, width_units: 1.0, typebar_index: Some(21) },
    KeyDef { id: KeyId::Char('s'), primary: "S", secondary: None, output: Some(('s', 'S')), row: 2, col_offset: 1.7, width_units: 1.0, typebar_index: Some(22) },
    KeyDef { id: KeyId::Char('d'), primary: "D", secondary: None, output: Some(('d', 'D')), row: 2, col_offset: 2.7, width_units: 1.0, typebar_index: Some(23) },
    KeyDef { id: KeyId::Char('f'), primary: "F", secondary: None, output: Some(('f', 'F')), row: 2, col_offset: 3.7, width_units: 1.0, typebar_index: Some(24) },
    KeyDef { id: KeyId::Char('g'), primary: "G", secondary: None, output: Some(('g', 'G')), row: 2, col_offset: 4.7, width_units: 1.0, typebar_index: Some(25) },
    KeyDef { id: KeyId::Char('h'), primary: "H", secondary: None, output: Some(('h', 'H')), row: 2, col_offset: 5.7, width_units: 1.0, typebar_index: Some(26) },
    KeyDef { id: KeyId::Char('j'), primary: "J", secondary: None, output: Some(('j', 'J')), row: 2, col_offset: 6.7, width_units: 1.0, typebar_index: Some(27) },
    KeyDef { id: KeyId::Char('k'), primary: "K", secondary: None, output: Some(('k', 'K')), row: 2, col_offset: 7.7, width_units: 1.0, typebar_index: Some(28) },
    KeyDef { id: KeyId::Char('l'), primary: "L", secondary: None, output: Some(('l', 'L')), row: 2, col_offset: 8.7, width_units: 1.0, typebar_index: Some(29) },
    KeyDef { id: KeyId::Char(';'), primary: ";", secondary: Some(":"), output: Some((';', ':')), row: 2, col_offset: 9.7, width_units: 1.0, typebar_index: Some(30) },
    KeyDef { id: KeyId::Char('\''), primary: "'", secondary: Some("\""), output: Some(('\'', '"')), row: 2, col_offset: 10.7, width_units: 1.0, typebar_index: Some(31) },

    // Row 3: Bottom Alpha + Shift keys
    KeyDef { id: KeyId::LeftShift, primary: "SHIFT", secondary: None, output: None, row: 3, col_offset: 0.0, width_units: 1.25, typebar_index: None },
    KeyDef { id: KeyId::Char('z'), primary: "Z", secondary: None, output: Some(('z', 'Z')), row: 3, col_offset: 1.25, width_units: 1.0, typebar_index: Some(32) },
    KeyDef { id: KeyId::Char('x'), primary: "X", secondary: None, output: Some(('x', 'X')), row: 3, col_offset: 2.25, width_units: 1.0, typebar_index: Some(33) },
    KeyDef { id: KeyId::Char('c'), primary: "C", secondary: None, output: Some(('c', 'C')), row: 3, col_offset: 3.25, width_units: 1.0, typebar_index: Some(34) },
    KeyDef { id: KeyId::Char('v'), primary: "V", secondary: None, output: Some(('v', 'V')), row: 3, col_offset: 4.25, width_units: 1.0, typebar_index: Some(35) },
    KeyDef { id: KeyId::Char('b'), primary: "B", secondary: None, output: Some(('b', 'B')), row: 3, col_offset: 5.25, width_units: 1.0, typebar_index: Some(36) },
    KeyDef { id: KeyId::Char('n'), primary: "N", secondary: None, output: Some(('n', 'N')), row: 3, col_offset: 6.25, width_units: 1.0, typebar_index: Some(37) },
    KeyDef { id: KeyId::Char('m'), primary: "M", secondary: None, output: Some(('m', 'M')), row: 3, col_offset: 7.25, width_units: 1.0, typebar_index: Some(38) },
    KeyDef { id: KeyId::Char(','), primary: ",", secondary: Some("<"), output: Some((',', '<')), row: 3, col_offset: 8.25, width_units: 1.0, typebar_index: Some(39) },
    KeyDef { id: KeyId::Char('.'), primary: ".", secondary: Some(">"), output: Some(('.', '>')), row: 3, col_offset: 9.25, width_units: 1.0, typebar_index: Some(40) },
    KeyDef { id: KeyId::Char('/'), primary: "/", secondary: Some("?"), output: Some(('/', '?')), row: 3, col_offset: 10.25, width_units: 1.0, typebar_index: Some(41) },
    KeyDef { id: KeyId::RightShift, primary: "SHIFT", secondary: None, output: None, row: 3, col_offset: 11.4, width_units: 1.25, typebar_index: None },

    // Row 4: Tab + Spacebar (symmetrically centered around col 6.325)
    KeyDef { id: KeyId::Tab, primary: "TAB", secondary: None, output: None, row: 4, col_offset: 0.35, width_units: 1.3, typebar_index: None },
    KeyDef { id: KeyId::Space, primary: "", secondary: None, output: None, row: 4, col_offset: 2.325, width_units: 8.0, typebar_index: None },
];

pub const TYPEBAR_COUNT: usize = 42;
pub const MARGIN_BELL_COLUMN: usize = 54;
pub const MAX_LINE_COLUMNS: usize = 59;

/// Maps any typed character to its physical keycap and typebar index.
pub fn resolve_key_for_char(ch: char) -> (KeyId, Option<usize>) {
    if ch == ' ' {
        return (KeyId::Space, None);
    }
    if ch == '\t' {
        return (KeyId::Tab, None);
    }
    if ch == '\n' {
        return (KeyId::Enter, None);
    }
    let lower = ch.to_ascii_lowercase();
    for def in KEYBOARD_LAYOUT {
        if let Some((base, shifted)) = def.output
            && (ch == base || ch == shifted || lower == base)
        {
            return (def.id, def.typebar_index);
        }
    }
    // Fallback for characters without a dedicated keycap (e.g. '+' or '='):
    // still swing a central typebar so the machine reacts authentically.
    let fallback_bar = (ch as usize) % TYPEBAR_COUNT;
    (KeyId::Char(lower), Some(fallback_bar))
}

/// Active upward swing of a single steel typebar toward the ribbon/platen anvil.
#[derive(Debug, Clone)]
pub struct TypebarStrike {
    pub index: usize,
    /// Progress from 0.0 (start) -> 1.0 (returned to rest basket). Strikes platen at 0.30.
    pub progress: f32,
}

/// Mechanical animation & carriage state synced with the active note.
#[derive(Debug, Clone)]
pub struct TypewriterMechanics {
    pub key_depression: HashMap<KeyId, f32>,
    pub active_typebars: Vec<TypebarStrike>,
    pub carriage_column_smooth: f32,
    pub platen_angle: f32,
    pub spool_angle: f32,
    pub vibrator_lift: f32,
    pub return_lever_swing: f32,
    pub bell_ring_flash: f32,
    pub paper_shake_y: f32,
    pub ink_color: InkColor,
    pub bell_armed: bool,
    pub total_keystrokes: u64,
}

impl Default for TypewriterMechanics {
    fn default() -> Self {
        Self {
            key_depression: HashMap::new(),
            active_typebars: Vec::with_capacity(8),
            carriage_column_smooth: 0.0,
            platen_angle: 0.0,
            spool_angle: 0.0,
            vibrator_lift: 0.0,
            return_lever_swing: 0.0,
            bell_ring_flash: 0.0,
            paper_shake_y: 0.0,
            ink_color: InkColor::Black,
            bell_armed: true,
            total_keystrokes: 0,
        }
    }
}

impl TypewriterMechanics {
    /// Registers a keystroke strike on the machine, firing keycap, typebar, ribbon, and platen animations.
    pub fn trigger_char_strike(&mut self, ch: char) {
        let (key_id, typebar) = resolve_key_for_char(ch);
        self.key_depression.insert(key_id, 1.0);
        if ch.is_ascii_uppercase() || "!@#$%^&*()_+:\"<>?".contains(ch) {
            self.key_depression.insert(KeyId::LeftShift, 0.75);
        }

        if let Some(bar_idx) = typebar {
            self.active_typebars.push(TypebarStrike {
                index: bar_idx,
                progress: 0.0,
            });
            self.vibrator_lift = 1.0;
            self.paper_shake_y = 1.0;
        }

        self.spool_angle = (self.spool_angle + 0.14) % std::f32::consts::TAU;
        self.total_keystrokes += 1;
    }

    pub fn trigger_backspace(&mut self) {
        self.key_depression.insert(KeyId::Backspace, 1.0);
        self.spool_angle = (self.spool_angle - 0.06).rem_euclid(std::f32::consts::TAU);
    }

    pub fn trigger_carriage_return(&mut self) {
        self.key_depression.insert(KeyId::Enter, 1.0);
        self.return_lever_swing = 1.0;
        self.platen_angle = (self.platen_angle + 0.55) % std::f32::consts::TAU;
        self.bell_armed = true;
    }

    pub fn trigger_bell(&mut self) {
        self.bell_ring_flash = 1.0;
        self.bell_armed = false;
    }

    /// Advances all mechanical springs and carriage damping for `dt` seconds.
    pub fn step(&mut self, dt: f32, target_column: f32) {
        let dt = dt.clamp(0.0, 0.05);

        // Depressed keys snap back quickly under coil springs.
        self.key_depression.retain(|_, v| {
            *v = (*v - dt * 9.5).max(0.0);
            *v > 0.005
        });

        // Typebars snap up fast and settle slightly slower into the slotted comb.
        for strike in &mut self.active_typebars {
            strike.progress += dt * 7.2;
        }
        self.active_typebars.retain(|s| s.progress < 1.0);

        // Ribbon vibrator fork, carriage return lever, bell flash, paper impact micro-bounce.
        self.vibrator_lift = (self.vibrator_lift - dt * 8.0).max(0.0);
        self.return_lever_swing = (self.return_lever_swing - dt * 4.2).max(0.0);
        self.bell_ring_flash = (self.bell_ring_flash - dt * 2.2).max(0.0);
        self.paper_shake_y = (self.paper_shake_y - dt * 18.0).max(0.0);

        // Smooth carriage travel toward current cursor column.
        let lerp_rate = 1.0 - (-dt * 18.0).exp();
        self.carriage_column_smooth += (target_column - self.carriage_column_smooth) * lerp_rate;
    }

    /// Returns whether any mechanical animation is still active so UI can request repaints cleanly.
    pub fn is_animating(&self, target_column: f32) -> bool {
        !self.key_depression.is_empty()
            || !self.active_typebars.is_empty()
            || self.vibrator_lift > 0.01
            || self.return_lever_swing > 0.01
            || self.bell_ring_flash > 0.01
            || self.paper_shake_y > 0.01
            || (target_column - self.carriage_column_smooth).abs() > 0.02
    }
}

/// Snapshot for undo/redo history.
#[derive(Debug, Clone)]
struct EditSnapshot {
    chars: Vec<StyledChar>,
    cursor: usize,
}

/// A single manuscript sheet / note document.
#[derive(Debug, Clone)]
pub struct NoteDocument {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub chars: Vec<StyledChar>,
    pub cursor: usize,
    pub pinned: bool,
    undo_stack: Vec<EditSnapshot>,
    redo_stack: Vec<EditSnapshot>,
}

/// Sound event emitted by document editing actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanicalSoundEvent {
    KeyClack,
    SpaceThud,
    BackspaceClick,
    CarriageReturn,
    MarginBell,
}

impl NoteDocument {
    pub fn new(id: impl Into<String>, title: impl Into<String>, initial_text: &str) -> Self {
        let now = Utc::now().to_rfc3339();
        let chars: Vec<StyledChar> = initial_text
            .chars()
            .enumerate()
            .map(|(idx, ch)| StyledChar::stamp(ch, InkColor::Black, idx))
            .collect();
        let cursor = chars.len();
        Self {
            id: id.into(),
            title: title.into(),
            created_at: now.clone(),
            updated_at: now,
            chars,
            cursor,
            pinned: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn from_parts(
        id: String,
        title: String,
        created_at: String,
        updated_at: String,
        text: &str,
        red_indices: &[usize],
        pinned: bool,
    ) -> Self {
        let mut chars = Vec::with_capacity(text.chars().count());
        let mut red_cursor = 0usize;
        for (idx, ch) in text.chars().enumerate() {
            while red_cursor < red_indices.len() && red_indices[red_cursor] < idx {
                red_cursor += 1;
            }
            let ink = if red_cursor < red_indices.len() && red_indices[red_cursor] == idx {
                InkColor::Red
            } else {
                InkColor::Black
            };
            chars.push(StyledChar::stamp(ch, ink, idx));
        }
        let cursor = chars.len();
        Self {
            id,
            title,
            created_at,
            updated_at,
            chars,
            cursor,
            pinned,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn plain_text(&self) -> String {
        self.chars.iter().map(|c| c.ch).collect()
    }

    pub fn red_indices(&self) -> Vec<usize> {
        self.chars
            .iter()
            .enumerate()
            .filter_map(|(idx, c)| (c.ink == InkColor::Red).then_some(idx))
            .collect()
    }

    pub fn word_count(&self) -> usize {
        self.plain_text().split_whitespace().count()
    }

    pub fn line_count(&self) -> usize {
        1 + self.chars.iter().filter(|c| c.ch == '\n').count()
    }

    /// Returns `(line_index, column_index)` (0-based) for the current cursor.
    pub fn cursor_line_col(&self) -> (usize, usize) {
        let mut line = 0usize;
        let mut col = 0usize;
        for sc in self.chars.iter().take(self.cursor.min(self.chars.len())) {
            if sc.ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    /// Moves cursor to `(target_line, target_col)` clamped to line boundaries.
    pub fn set_cursor_line_col(&mut self, target_line: usize, target_col: usize) {
        let mut line = 0usize;
        let mut col = 0usize;
        for (idx, sc) in self.chars.iter().enumerate() {
            if line == target_line && (col == target_col || sc.ch == '\n') {
                self.cursor = idx;
                return;
            }
            if sc.ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }
        self.cursor = self.chars.len();
    }

    fn push_undo(&mut self) {
        const MAX_UNDO: usize = 128;
        if self.undo_stack.len() >= MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditSnapshot {
            chars: self.chars.clone(),
            cursor: self.cursor,
        });
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(EditSnapshot {
                chars: self.chars.clone(),
                cursor: self.cursor,
            });
            self.chars = prev.chars;
            self.cursor = prev.cursor.min(self.chars.len());
            self.updated_at = Utc::now().to_rfc3339();
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(EditSnapshot {
                chars: self.chars.clone(),
                cursor: self.cursor,
            });
            self.chars = next.chars;
            self.cursor = next.cursor.min(self.chars.len());
            self.updated_at = Utc::now().to_rfc3339();
            true
        } else {
            false
        }
    }

    /// Inserts a character at cursor, optionally auto-wrapping at the physical right stop,
    /// and emits mechanical events + sounds.
    pub fn type_char(
        &mut self,
        ch: char,
        mech: &mut TypewriterMechanics,
        auto_wrap: bool,
    ) -> Vec<MechanicalSoundEvent> {
        let mut sounds = Vec::with_capacity(2);
        self.push_undo();

        let (_, col) = self.cursor_line_col();

        // Auto-wrap right at the physical right margin line.
        if auto_wrap && ch != '\n' && col >= MAX_LINE_COLUMNS {
            self.chars.insert(
                self.cursor,
                StyledChar::stamp('\n', mech.ink_color, self.cursor),
            );
            self.cursor += 1;
            mech.trigger_carriage_return();
            sounds.push(MechanicalSoundEvent::CarriageReturn);
            if ch == ' ' {
                self.updated_at = Utc::now().to_rfc3339();
                return sounds;
            }
        }

        let stamped = StyledChar::stamp(ch, mech.ink_color, self.cursor + mech.total_keystrokes as usize);
        self.chars.insert(self.cursor, stamped);
        self.cursor += 1;
        self.updated_at = Utc::now().to_rfc3339();

        if ch == '\n' {
            mech.trigger_carriage_return();
            sounds.push(MechanicalSoundEvent::CarriageReturn);
        } else {
            mech.trigger_char_strike(ch);
            if ch == ' ' {
                sounds.push(MechanicalSoundEvent::SpaceThud);
            } else {
                sounds.push(MechanicalSoundEvent::KeyClack);
            }

            let (_, new_col) = self.cursor_line_col();
            if new_col >= MARGIN_BELL_COLUMN && mech.bell_armed {
                mech.trigger_bell();
                sounds.push(MechanicalSoundEvent::MarginBell);
            } else if new_col < MARGIN_BELL_COLUMN.saturating_sub(4) {
                mech.bell_armed = true;
            }
        }

        sounds
    }

    /// Inserts a string (e.g. from paste or tab expansion) without spamming audio.
    pub fn insert_text(&mut self, text: &str, ink: InkColor) {
        if text.is_empty() {
            return;
        }
        self.push_undo();
        for ch in text.chars() {
            if ch == '\r' {
                continue;
            }
            if ch == '\t' {
                for _ in 0..4 {
                    self.chars.insert(
                        self.cursor,
                        StyledChar::stamp(' ', ink, self.cursor),
                    );
                    self.cursor += 1;
                }
            } else {
                self.chars.insert(
                    self.cursor,
                    StyledChar::stamp(ch, ink, self.cursor),
                );
                self.cursor += 1;
            }
        }
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn backspace(&mut self, mech: &mut TypewriterMechanics) -> Option<MechanicalSoundEvent> {
        if self.cursor == 0 {
            return None;
        }
        self.push_undo();
        self.cursor -= 1;
        self.chars.remove(self.cursor);
        self.updated_at = Utc::now().to_rfc3339();
        mech.trigger_backspace();
        Some(MechanicalSoundEvent::BackspaceClick)
    }

    pub fn delete_forward(&mut self, mech: &mut TypewriterMechanics) -> Option<MechanicalSoundEvent> {
        if self.cursor >= self.chars.len() {
            return None;
        }
        self.push_undo();
        self.chars.remove(self.cursor);
        self.updated_at = Utc::now().to_rfc3339();
        mech.trigger_backspace();
        Some(MechanicalSoundEvent::BackspaceClick)
    }

    pub fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        if self.cursor < self.chars.len() {
            self.cursor += 1;
        }
    }

    pub fn move_up(&mut self) {
        let (line, col) = self.cursor_line_col();
        if line > 0 {
            self.set_cursor_line_col(line - 1, col);
        }
    }

    pub fn move_down(&mut self) {
        let (line, col) = self.cursor_line_col();
        if line + 1 < self.line_count() {
            self.set_cursor_line_col(line + 1, col);
        }
    }

    pub fn move_line_home(&mut self) {
        let (line, _) = self.cursor_line_col();
        self.set_cursor_line_col(line, 0);
    }

    pub fn move_line_end(&mut self) {
        let (line, _) = self.cursor_line_col();
        self.set_cursor_line_col(line, usize::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_and_bell_margin_trigger() {
        let mut doc = NoteDocument::new("1", "Draft", "");
        let mut mech = TypewriterMechanics::default();

        for i in 0..MARGIN_BELL_COLUMN {
            let ch = if i % 6 == 5 { ' ' } else { 'a' };
            let sounds = doc.type_char(ch, &mut mech, false);
            if i + 1 == MARGIN_BELL_COLUMN {
                assert!(sounds.contains(&MechanicalSoundEvent::MarginBell));
            }
        }
        assert!(!mech.bell_armed);

        let ret_sounds = doc.type_char('\n', &mut mech, false);
        assert_eq!(ret_sounds, vec![MechanicalSoundEvent::CarriageReturn]);
        assert!(mech.bell_armed);
        assert_eq!(doc.cursor_line_col(), (1, 0));
    }

    #[test]
    fn red_ink_and_undo_redo_preserve_ink() {
        let mut doc = NoteDocument::new("2", "Ink Test", "Black ");
        let mut mech = TypewriterMechanics {
            ink_color: InkColor::Red,
            ..Default::default()
        };
        doc.type_char('R', &mut mech, false);
        doc.type_char('e', &mut mech, false);
        doc.type_char('d', &mut mech, false);

        assert_eq!(doc.plain_text(), "Black Red");
        assert_eq!(doc.red_indices(), vec![6, 7, 8]);

        assert!(doc.undo());
        assert_eq!(doc.plain_text(), "Black Re");
        assert!(doc.redo());
        assert_eq!(doc.plain_text(), "Black Red");
        assert_eq!(doc.red_indices(), vec![6, 7, 8]);
    }

    #[test]
    fn auto_wrap_stops_at_right_margin_line() {
        let mut doc = NoteDocument::new("3", "Margin", "");
        let mut mech = TypewriterMechanics::default();

        for _ in 0..MAX_LINE_COLUMNS {
            doc.type_char('x', &mut mech, true);
        }
        assert_eq!(doc.cursor_line_col(), (0, MAX_LINE_COLUMNS));

        doc.type_char('y', &mut mech, true);
        assert_eq!(doc.cursor_line_col(), (1, 1));
    }
}
