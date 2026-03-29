const OFFSET: u8 = b'a';

pub fn word2letter_count(word: &[u8], count: &mut [u8; 32]) {
    count.fill(0);
    let filtered = word.iter().filter(|b| b.is_ascii_alphabetic());
    for letter in filtered {
        let lower: u8 = letter.to_ascii_lowercase();
        let modified: u8 = lower.saturating_sub(OFFSET);
        let masked: u8 = modified & 0x1f;
        let prev: u8 = count[masked as usize];
        let next: u8 = prev.saturating_add(1);
        let cnt: &mut u8 = &mut count[masked as usize];
        *cnt = next;
    }

    count[31] = 0;
    count[30] = 0;
    count[29] = 0;
    count[28] = 0;
    count[27] = 0;
    count[26] = 0;
}

pub const fn index2letter(index: u8) -> char {
    let masked: u8 = index & 0x1f;
    let modified: u8 = masked.saturating_add(OFFSET);
    modified as char
}
