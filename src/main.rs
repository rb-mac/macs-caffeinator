use pancurses::{endwin, initscr, Window, Input};
use std::process::ExitCode;
use std::collections::VecDeque;
use rand::seq::IndexedRandom;
use std::time::{Duration, Instant};
use enigo::{Coordinate, Enigo, Mouse, Settings};

const MIN_COLUMNS: i32 = 70;
const MIN_ROWS: i32 = 15;
const ART_WIDTH: i32 = 19;

fn draw_screen(window: &Window, art: &[&str; 12], log: &VecDeque<String>, animation_step: u64,) {
    let (rows, columns) = window.get_max_yx();
    window.erase();

    // Also handle the terminal shrinking after startup
    if rows < MIN_ROWS || columns < MIN_COLUMNS {
        window.refresh();
        return;
    }

    let art_left = columns - ART_WIDTH - 1;
    let log_width = (art_left - 1) as usize;

    // bottom and top row are reserved
    let log_height  = (rows - 2) as usize;
    let first_visible = log.len().saturating_sub(log_height);

    for (row, line) in log.iter().skip(first_visible).enumerate() {
        // this clipping assumes the log contains printale ASCII
        let clipped: String = line.chars().take(log_width).collect();
        window.mvaddstr(1 + row as i32, 0, &clipped);
    }

    for (offset, line) in art.iter().enumerate() {
        window.mvaddstr(1 + offset as i32, art_left, *line);
    }

    //window.mvaddstr(rows - 1, 0, "Ctrl+C to exit");
    let marker_column = (animation_step % columns as u64) as usize;
    let footer: String = (0..columns as usize)
        .map(|column| if column == marker_column { '▓' } else { '░' })
        .collect();
    window.mvaddstr(rows - 1,0,&footer);

    window.mvaddstr(0,0,"Pouring Caffeine...");
    window.refresh();
}

fn window_check(window: &Window) -> Result<(), String> {
	let (rows, columns) = window.get_max_yx();

	if columns < MIN_COLUMNS || rows < MIN_ROWS {
		return Err(format!(
			"Terminal is {columns} columns by {rows} rows. \
			Resize it to at least {MIN_COLUMNS} columns by {MIN_ROWS} rows."
		));
	}

	run_app(window);
	Ok(())
}

fn run_app(window: &Window) {
    let art = [
        "   .----.      (",
        "  /      \\      )",
        "  | o  o |    ___",
        "  |  /\\  |   |   |)",
        "  \\ \\__/ /   |___|",
        "   '----'     //",
        "  __|  |__   //",
        " /   \\/   \\_//",
        "| |  || |\\__/",
        "| |  || |",
        "| |  || |",
        "\\_|__||_|",
    ];

    const MAX_LOG_LINES: usize = 1_000;

    let mut log = VecDeque::<String>::new();
    let mut mouse = Enigo::new(&Settings::default()).ok();
    //let mut line_number = 0;

    window.keypad(true);
    window.timeout(250);
    
    let animation_started = Instant::now();
    let mut animation_step = 0;
    draw_screen(window, &art, &log, animation_step);

    //draw_screen(window, &art, &log);

    let pre_fix = [ "Caffeine injected",
                    "Coffee stirred",
                    "Bowl of sugar added",
                    "Sweetener injected",
                    "Jazz turned to 11",
                    "Raised coffee temperature",
                    "Pinched knee",
                    "Raised caffeine",
                    "Added Coffee beans",
                    "Added adrenaline",
                    "Insulin added",
                    ];
    let post_fix = [
                    "blood pumps!!",
                    "heart rate skyrockets!!",
                    "patient shakes!",
                    "pulse active!!",
                    "adds a bad taste!!",
                    "patient jumps!!",
                    "skin starts to tickle!!",
    ];
    let mut rng = rand::rng();
    let random_delay = || Duration::from_secs(rand::random_range(30..=290));
    let mut next_line_at = Instant::now() + random_delay();

    loop {
        let resized = match window.getch() {
            Some(Input::Character('\x03')) => break,
            Some(Input::KeyResize) => true,
            _ => false,
        };

        let elapsed_seconds = animation_started.elapsed().as_secs();
        if resized || elapsed_seconds != animation_step {
            animation_step = elapsed_seconds;
            draw_screen(window, &art, &log, animation_step);
        }
    
        if Instant::now() < next_line_at {
            continue;
        }

        // here the algorithm begins
        if let (Some(prfix), Some(pofix)) =
            (pre_fix.choose(&mut rng), post_fix.choose(&mut rng))
        {
            if log.len() == MAX_LOG_LINES {
                log.pop_front();
            }
            let now = chrono::Local::now();
            let time = now.format("%H:%M:%S");
            log.push_back(format!("{time}: {prfix} - {pofix}"));
            if let Some(mouse) = mouse.as_mut() {
                let _ = mouse.move_mouse(1, 0, Coordinate::Rel);
            }

            draw_screen(window, &art, &log,animation_step);
                
        }

        next_line_at = Instant::now() + random_delay();
    }
}


fn main() -> ExitCode {
	let window = initscr();
	pancurses::raw();
	pancurses::noecho();

	let result = window_check(&window);
	endwin();

	if let Err(message) = result {
		eprintln!("{message}");
		return ExitCode::FAILURE;
	}

	ExitCode::SUCCESS
}
