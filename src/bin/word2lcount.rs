use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;

use rs_word2lcount::index2letter;
use rs_word2lcount::word2letter_count;

fn print_count_info(word: &str, count: &[u8; 32]) -> Result<(), io::Error> {
    let count: &[u8] = &count[..26];
    for (ix, count) in count.iter().enumerate() {
        let letter: char = index2letter((ix & 0xff) as u8);
        println!("letter:{letter}	count:{count}	word:{word}");
    }
    Ok(())
}

fn lines2counts2prints<I, W>(lines: I, mut wtr: W) -> Result<(), io::Error>
where
    I: Iterator<Item = Result<String, io::Error>>,
    W: Write,
{
    let mut buf: [u8; 32] = [0; 32];
    for rline in lines {
        let line: String = rline?;
        let word: &str = line.as_str();
        word2letter_count(word.as_bytes(), &mut buf);
        print_count_info(word, &buf)?;
    }
    wtr.flush()
}

fn main() -> Result<(), io::Error> {
    let o = io::stdout();
    let mut ol = o.lock();
    lines2counts2prints(io::stdin().lock().lines(), BufWriter::new(&mut ol))?;
    ol.flush()
}
