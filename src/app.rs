use std::{
    io::{BufReader, Cursor},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tachyonfx::{
    fx::{self},
    Duration as FxDuration, Effect, EffectRenderer, Interpolation, Shader,
};
use vt100::Parser;

use crate::{
    animation::{descriptions, Animation, Animations, VT100_COLS, VT100_ROWS},
    charset::Charsets,
    event::{handle_key_events, Event, EventHandler},
    fps::Fps,
    Args,
};
use color_eyre::Result;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::{Line, ToLine},
    widgets::{
        block::{Position, Title},
        Block, List, ListState, Scrollbar, ScrollbarOrientation, ScrollbarState,
    },
    DefaultTerminal, Frame,
};

pub struct App {
    /// Arguments.
    pub args: Args,
    /// Is the application running?
    pub is_running: bool,
    /// Is the UI toggled?
    pub is_toggled: bool,
    /// Event handler.
    pub event_handler: EventHandler,
    /// List state.
    pub list_state: ListState,
    /// Animations.
    pub animations: Vec<String>,
    /// Animation widget.
    pub animation: Animation,
    /// Animation area.
    pub animation_area: Rect,
    /// Frame interval for stable FPS.
    pub frame_interval: Duration,
    /// FPS counter widget.
    pub fps: Fps,
    /// Terminal effect.
    pub effect: Effect,
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new(event_handler: EventHandler, args: Args) -> Self {
        let effect = fx::coalesce((800, Interpolation::SineOut));
        Self {
            is_running: true,
            is_toggled: true,
            event_handler,
            list_state: ListState::default().with_selected(Some(0)),
            animations: Animations::iter().map(|a| a.to_string()).collect(),
            animation: Animation::default(),
            animation_area: Rect::default(),
            frame_interval: Duration::from_secs_f32(1.0 / args.fps),
            fps: Fps::default(),
            effect,
            args,
        }
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        let mut accumulator = Duration::new(0, 0);
        let mut last_tick = Instant::now();
        let list_width = self
            .animations
            .iter()
            .map(|a| a.len())
            .max()
            .unwrap_or_default();
        if let Some(position) = self
            .args
            .file
            .as_ref()
            .and_then(|file| self.animations.iter().position(|anim| file == anim))
        {
            self.is_toggled = false;
            self.list_state.select(Some(position));
        } else if self.args.file.is_some() {
            color_eyre::eyre::bail!("unknown file, please select one of {:?}", self.animations);
        }
        // A file given on the command line plays at once, once the first
        // draw has measured the area it plays in.
        let mut play_file = self.args.file.is_some();
        // SIGTERM and SIGHUP end it like q, so the terminal is put back
        let stop = Arc::new(AtomicBool::new(false));
        for signal in [
            signal_hook::consts::SIGTERM,
            #[cfg(unix)]
            signal_hook::consts::SIGHUP,
        ] {
            signal_hook::flag::register(signal, Arc::clone(&stop))?;
        }
        while self.is_running && !stop.load(Ordering::Relaxed) {
            terminal.draw(|frame| self.draw(frame, list_width))?;
            if play_file {
                play_file = false;
                self.start_animation();
                self.event_handler.sender.send(Event::Tick)?;
            }
            let event = self.event_handler.next()?;
            match event {
                Event::Tick => {
                    self.fps.tick();
                    accumulator += last_tick.elapsed();
                    while accumulator >= self.frame_interval {
                        if !self.animation.is_rendered {
                            self.event_handler.sender.send(Event::Tick)?;
                        }
                        accumulator -= self.frame_interval;
                    }
                    last_tick = Instant::now();
                }
                Event::Key(key_event) => handle_key_events(key_event, &mut self)?,
                Event::Mouse(_) => {}
                // the animation keeps its 80x24; the next draw re-centres it
                Event::Resize(_, _) => {}
            }
        }
        Ok(())
    }

    /// Renders the user interface.
    fn draw(&mut self, frame: &mut Frame, list_width: usize) {
        let area = Layout::new(
            Direction::Horizontal,
            [
                Constraint::Min((list_width as u16 + 5) * self.is_toggled as u16),
                Constraint::Percentage(100),
            ],
        )
        .split(frame.area());

        let mut lines = Vec::new();
        let selected = self.list_state.selected().unwrap_or_default();
        for (i, animation) in self.animations.iter().enumerate() {
            let distance = (i as isize - selected as isize).abs() as f64;
            let adjusted_brightness = (100. - distance * 2.).max(30.);
            let color = Color::from_hsl(0.0, 0.0, adjusted_brightness);
            let line = animation.to_line().style(Style::default().fg(color));
            lines.push(line);
        }

        frame.render_stateful_widget(
            List::new(lines)
                .block(
                    Block::bordered()
                        .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
                        .title(
                            "VT100 Animations"
                                .fg(Color::Reset)
                                .bold()
                                .underlined()
                                .into_centered_line(),
                        ),
                )
                .highlight_style(if self.animation.is_rendered {
                    Style::default().fg(Color::Magenta).slow_blink()
                } else {
                    Style::default().fg(Color::Green)
                })
                .highlight_symbol("➤ "),
            area[0],
            &mut self.list_state,
        );
        if self.is_toggled {
            let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("↑"))
                .end_symbol(Some("↓"));
            let mut scrollbar_state = ScrollbarState::new(self.animations.len())
                .position(self.list_state.selected().unwrap_or_default());
            frame.render_stateful_widget(
                scrollbar,
                area[0].inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                &mut scrollbar_state,
            );
        }
        let mut block = Block::bordered()
            .border_style(Style::default().fg(Color::Rgb(100, 100, 100)))
            .title(Title::from(
                "theaTTYr 🎥"
                    .to_string()
                    .fg(Color::Reset)
                    .bold()
                    .into_centered_line(),
            ))
            .title(
                Title::from(Line::from(vec![
                    "|".into(),
                    self.list_state
                        .selected()
                        .map(|i| self.animations[i].clone())
                        .unwrap_or_default()
                        .fg(Color::Reset)
                        .bold(),
                    ": ".into(),
                    self.list_state
                        .selected()
                        .and_then(|i| {
                            descriptions()
                                .get(self.animations[i].as_str())
                                .map(|v| v.to_string())
                        })
                        .unwrap_or_default()
                        .fg(Color::Reset)
                        .italic(),
                    "|".into(),
                ]))
                .alignment(Alignment::Left)
                .position(Position::Bottom),
            );

        self.animation_area = area[1].inner(Margin {
            vertical: 1,
            horizontal: 1,
        });

        if !self.animation.is_rendered {
            block = block.title(
                Title::from(Line::from(vec![
                    "|".into(),
                    "fps".italic(),
                    ": ".into(),
                    self.fps.to_string().into(),
                    "|".into(),
                ]))
                .alignment(Alignment::Right)
                .position(Position::Top),
            );
        }

        frame.render_widget(block, area[1]);
        frame.render_widget(&mut self.animation, self.animation_area);
        frame.render_effect(
            &mut self.effect,
            self.animation_area,
            FxDuration::from_millis(100),
        );
    }

    pub fn start_animation(&mut self) {
        // make room for the whole 80 columns; Tab brings the list back
        if self.animation_area.width < VT100_COLS {
            self.is_toggled = false;
        }
        let selected = self.list_state.selected().unwrap_or_default();
        let data = Animations::get(&self.animations[selected].clone())
            .expect("no animation found")
            .data
            .into_owned();
        self.animation = Animation {
            is_rendered: false,
            len: data.len() as u64,
            reader: BufReader::new(Cursor::new(data)),
            parser: Parser::new(VT100_ROWS, VT100_COLS, 0),
            started: Instant::now(),
            consumed: 0,
            // ten bits on the line for every byte: start, eight data, stop
            bytes_per_sec: (self.args.baud / 10).max(1),
            charsets: Charsets::default(),
        };
        self.effect.reset();
    }
}
