use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    style::{self, Color, Stylize},
    terminal::{self, Clear, ClearType},
    ExecutableCommand, QueueableCommand
};
use feo2matrix::Stream;
use std::io::Write;
use std::{
    io::{self, stdout},
    time::Duration
};

fn main() -> io::Result<()> {
    let mut stduot = stdout();
    terminal::enable_raw_mode()?;
    stduot.execute(terminal::EnterAlternateScreen).expect("Failed to enter screen");
    stduot.execute(cursor::Hide).expect("Something went wrong");

    let (cols, rows) = terminal::size()?;

    let mut streams: Vec<Stream> = (0..cols)
        .step_by(2)
        .map(|x| Stream::new(x, rows))
        .collect();

    loop {
        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        _ => {}
                    }
                }
            }
        }
        stduot.queue(Clear(ClearType::All))?;

        for stream in &mut streams {
            stream.update(rows);

            let head_y = stream.y as i16;
            for i in 0..stream.len {
                let draw_y = head_y - i as i16;

                if draw_y >= 0 && draw_y < rows as i16 {
                    let char_idx = i as usize % stream.char.len();
                    let ch = stream.char[char_idx];

                    // Color logic: Head is White, rest is Green
                    let styled_char = if i == 0 {
                        ch.with(Color::White).bold()
                    } else if i == 1 {
                        ch.with(Color::Green).attribute(style::Attribute::Bold)
                    } else {
                        ch.with(Color::DarkGreen)
                    };

                    stduot.queue(cursor::MoveTo(stream.x, draw_y as u16))?;
                    stduot.queue(style::PrintStyledContent(styled_char))?;
                }
            }
        }

        stduot.flush()?;
        std::thread::sleep(Duration::from_millis(30));
    }

    // 4. Cleanup
    stdout().execute(cursor::Show)?;
    stdout().execute(terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}
