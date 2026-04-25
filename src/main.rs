use clap::{Parser, ValueEnum};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use knit::{generate_pattern, parse_shape, Dimensions, Gauge, PatternPlan, ShapeKind, Unit};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Terminal,
};
use std::io::{self, IsTerminal};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum UnitArg {
    Cm,
    Inch,
}

impl From<UnitArg> for Unit {
    fn from(value: UnitArg) -> Self {
        match value {
            UnitArg::Cm => Unit::Cm,
            UnitArg::Inch => Unit::Inch,
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "knit")]
#[command(about = "Topology-aware knitting and crochet pattern generator")]
#[command(version)]
struct Cli {
    /// Shape to generate: hat/sphere, tube/sock, panel, torus, sweater
    #[arg(short, long, default_value = "hat")]
    shape: String,

    /// Circumference or width of the knitted surface
    #[arg(short = 'c', long, default_value_t = 20.0)]
    circumference: f32,

    /// Height/depth/length of the knitted surface
    #[arg(short = 'H', long, default_value_t = 8.0)]
    height: f32,

    /// Measurement unit for circumference and height
    #[arg(short, long, value_enum, default_value_t = UnitArg::Inch)]
    unit: UnitArg,

    /// Stitch gauge in stitches per inch
    #[arg(long, default_value_t = 5.0)]
    stitches_per_inch: f32,

    /// Row gauge in rows per inch
    #[arg(long, default_value_t = 7.0)]
    rows_per_inch: f32,

    /// Override total row count, useful for compact samples/tests
    #[arg(long)]
    rows: Option<u32>,

    /// Print text output even when a TTY is available
    #[arg(long)]
    no_tui: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let shape = parse_shape(&cli.shape).unwrap_or(ShapeKind::Sphere);
    let gauge = Gauge::new(cli.stitches_per_inch, cli.rows_per_inch)?;
    let plan = generate_pattern(
        shape,
        gauge,
        Dimensions {
            circumference: cli.circumference,
            height: cli.height,
            unit: cli.unit.into(),
        },
        cli.rows,
    )?;

    if cli.no_tui || !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        println!("{}", plan.render_text());
        return Ok(());
    }

    run_tui(plan)?;
    Ok(())
}

fn run_tui(plan: PatternPlan) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = loop {
        terminal.draw(|frame| draw(frame, &plan))?;
        if event::poll(std::time::Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break Ok(());
                }
            }
        }
    };

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn draw(frame: &mut ratatui::Frame<'_>, plan: &PatternPlan) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(9),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(frame.size());

    let header = vec![
        Line::from(vec![
            Span::styled(
                "Knit",
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" — topological pattern generator"),
        ]),
        Line::from(format!(
            "Shape: {} | {}",
            plan.shape,
            plan.topology.description()
        )),
        Line::from(format!(
            "Cast on {} sts | Curvature: {} | q/Esc quits",
            plan.cast_on, plan.curvature
        )),
    ];
    frame.render_widget(
        Paragraph::new(header).block(Block::default().title("Overview").borders(Borders::ALL)),
        chunks[0],
    );

    frame.render_widget(
        Paragraph::new(knit::ascii_topology_map(plan.shape))
            .block(
                Block::default()
                    .title("ASCII topology map")
                    .borders(Borders::ALL),
            )
            .wrap(Wrap { trim: false }),
        chunks[1],
    );

    let instructions = plan
        .rows
        .iter()
        .take(30)
        .map(|row| {
            format!(
                "Row {:>3}: {:>4} sts — {}. {}",
                row.row, row.stitch_count, row.action, row.note
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    frame.render_widget(
        Paragraph::new(instructions)
            .block(
                Block::default()
                    .title("Row instructions (first 30)")
                    .borders(Borders::ALL),
            )
            .wrap(Wrap { trim: false }),
        chunks[2],
    );

    let footer = if plan.warnings.is_empty() {
        "No warnings. Use swatch and fit checks before final project.".to_string()
    } else {
        format!("Warning: {}", plan.warnings.join(" | "))
    };
    frame.render_widget(
        Paragraph::new(footer).block(Block::default().title("Notes").borders(Borders::ALL)),
        chunks[3],
    );
}
