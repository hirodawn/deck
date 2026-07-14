//! echo — render Markdown as terminal slides.
//!
//! Split the document on horizontal rules (`---`) into slides; show one slide
//! at a time, centered, with syntax highlighting. Navigate with arrows/space.

mod markdown;

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use ratatui::backend::CrosstermBackend;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{Terminal};
use std::io::{self};

#[derive(Parser, Debug)]
#[command(name = "deck", version, about = "Render Markdown as terminal slides")]
struct Args {
    file: String,
    #[arg(long)]
    dump: bool,
    #[arg(long, default_value = "0")]
    slide: usize,
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let text = std::fs::read_to_string(&args.file)?;
    let slides = split_slides(&text);

    let ss = syntect::parsing::SyntaxSet::load_defaults_newlines();
    let ts = syntect::highlighting::ThemeSet::load_defaults();
    let theme = "base16-ocean.dark";

    let rendered: Vec<Vec<Line>> = slides
        .iter()
        .map(|s| markdown::render_lines(s, &ss, &ts, theme))
        .collect();

    if args.dump {
        let slide = args.slide.min(rendered.len().saturating_sub(1));
        for line in &rendered[slide] {
            let mut s = String::new();
            for sp in &line.spans {
                s.push_str(&sp.content);
            }
            println!("{}", s);
        }
        return Ok(());
    }

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut idx = 0usize;
    let n = rendered.len();
    loop {
        terminal.draw(|f| {
            let area = f.area();
            let blk = Block::default().style(Style::default().bg(Color::Rgb(18, 20, 28)));
            f.render_widget(blk, area);

            let lines = &rendered[idx];
            let max_w = lines
                .iter()
                .map(|l| l.spans.iter().map(|s| s.content.chars().count()).sum::<usize>())
                .max()
                .unwrap_or(0)
                .min(area.width as usize - 6);
            let col = (max_w.max(40)) as u16;
            let xo = (area.width.saturating_sub(col)) / 2;
            let total = lines.len() as u16;
            let yo = (area.height.saturating_sub(total)) / 2;

            let body = Rect { x: xo, y: yo, width: col, height: total };
            let title = if idx == 0 {
                " ✦ echo — title slide "
            } else {
                " ✦ echo "
            };
            let block = Block::default()
                .borders(Borders::NONE)
                .title(Span::styled(
                    title,
                    Style::default().fg(Color::Rgb(150, 155, 170)),
                ));
            let p = Paragraph::new(lines.clone()).block(block);
            f.render_widget(p, body);

            // footer: progress dots
            let fy = area.height.saturating_sub(1);
            let mut dots = String::new();
            for (i, _) in rendered.iter().enumerate() {
                dots.push(if i == idx { '●' } else { '○' });
                dots.push(' ');
            }
            let progress = format!("  {} / {}      ←/→ navigate · q quit", idx + 1, n);
            let line = Line::from(vec![
                Span::styled(dots, Style::default().fg(Color::Rgb(230, 180, 110))),
                Span::styled(progress, Style::default().fg(Color::Rgb(120, 125, 140))),
            ]);
            f.render_widget(
                Paragraph::new(line),
                Rect { x: 0, y: fy, width: area.width, height: 1 },
            );
            // slide number top-right
            let top = format!(" {} / {} ", idx + 1, n);
            f.render_widget(
                Paragraph::new(Span::styled(top, Style::default().fg(Color::Rgb(90, 95, 110)))).alignment(ratatui::layout::Alignment::Right),
                Rect { x: area.width.saturating_sub(12), y: 0, width: 12, height: 1 },
            );
        })?;

        if event::poll(std::time::Duration::from_millis(120))? {
            if let Event::Key(k) = event::read()? {
                if k.kind != KeyEventKind::Press {
                    continue;
                }
                match k.code {
                    KeyCode::Right | KeyCode::Down | KeyCode::PageDown | KeyCode::Char(' ') | KeyCode::Char('j') => {
                        if idx + 1 < n { idx += 1; }
                    }
                    KeyCode::Left | KeyCode::Up | KeyCode::PageUp | KeyCode::Char('k') => {
                        idx = idx.saturating_sub(1);
                    }
                    KeyCode::Home | KeyCode::Char('g') => idx = 0,
                    KeyCode::End | KeyCode::Char('G') => idx = n.saturating_sub(1),
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => {}
                }
            }
        }
    }

    execute!(io::stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

use ratatui::layout::Rect;

/// Split a markdown document into slide strings on `---` horizontal rules
/// (a line that is exactly `---`, possibly with surrounding blank lines).
fn split_slides(text: &str) -> Vec<String> {
    let mut slides: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t == "---" || t == "***" || t == "___" {
            slides.push(std::mem::take(&mut current).trim_end().to_string());
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    slides.push(current.trim_end().to_string());
    let out: Vec<String> = slides.into_iter().filter(|s| !s.is_empty()).collect();
    if out.is_empty() { vec![text.to_string()] } else { out }
}
