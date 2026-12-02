//! Execution, timing, and output formatting for Advent of Code day binaries.

use std::env;
use std::fmt;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;
use std::time::Instant;

use crate::error::RunnerError;
use crate::input;
use crate::puzzle_id::PuzzleId;

/// Individual part of an Advent of Code puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Advent of Code puzzles have a fixed two-part structure"
)]
pub enum Part {
    /// First puzzle part.
    One,
    /// Second puzzle part.
    Two,
}

impl fmt::Display for Part {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One => formatter.write_str("part 1"),
            Self::Two => formatter.write_str("part 2"),
        }
    }
}

/// Which puzzle parts a day binary should execute.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Part selection covers the fixed two-part Advent of Code structure"
)]
pub enum PartSelection {
    /// Execute both part 1 and part 2.
    #[default]
    Both,
    /// Execute only part 1.
    One,
    /// Execute only part 2.
    Two,
}

impl PartSelection {
    /// Returns whether `part` should execute under this selection.
    #[must_use]
    pub fn includes(self, part: Part) -> bool {
        match (self, part) {
            (Self::Both, _) | (Self::One, Part::One) | (Self::Two, Part::Two) => true,
            (Self::One, Part::Two) | (Self::Two, Part::One) => false,
        }
    }
}

impl FromStr for PartSelection {
    type Err = RunnerError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "1" => Ok(Self::One),
            "2" => Ok(Self::Two),
            "both" => Ok(Self::Both),
            other => Err(RunnerError::InvalidArgs {
                message: format!("invalid `--part` value `{other}`: expected `1`, `2`, or `both`"),
            }),
        }
    }
}

/// Runtime options parsed from a day binary's command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOptions {
    part: PartSelection,
    input_path: Option<PathBuf>,
    show_timing: bool,
    show_help: bool,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl RunOptions {
    /// Creates default runtime options running both parts with timing enabled.
    #[must_use]
    pub fn new() -> Self {
        Self {
            part: PartSelection::Both,
            input_path: None,
            show_timing: true,
            show_help: false,
        }
    }

    /// Parses runtime options from command-line arguments excluding the binary name.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::InvalidArgs`] if an unknown flag or invalid value is supplied.
    pub fn from_args<I>(args: I) -> Result<Self, RunnerError>
    where
        I: IntoIterator<Item = String>,
    {
        let mut options = Self::new();
        let mut iter = args.into_iter();

        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    options.show_help = true;
                }
                "--timing" => {
                    options.show_timing = true;
                }
                "--no-timing" => {
                    options.show_timing = false;
                }
                "--part" => {
                    let value = iter.next().ok_or_else(|| RunnerError::InvalidArgs {
                        message: String::from(
                            "expected a value after `--part` (`1`, `2`, or `both`)",
                        ),
                    })?;
                    options.part = value.parse()?;
                }
                "--input" => {
                    let value = iter.next().ok_or_else(|| RunnerError::InvalidArgs {
                        message: String::from("expected a file path after `--input`"),
                    })?;
                    options.input_path = Some(PathBuf::from(value));
                }
                other => {
                    return Err(RunnerError::InvalidArgs {
                        message: format!(
                            "unrecognized argument `{other}`; pass `--help` for usage"
                        ),
                    });
                }
            }
        }

        Ok(options)
    }

    /// Returns which puzzle parts will run.
    #[must_use]
    pub fn part(&self) -> PartSelection {
        self.part
    }

    /// Sets which puzzle parts will run.
    pub fn set_part(&mut self, part: PartSelection) {
        self.part = part;
    }

    /// Returns the explicit input file override, if provided.
    #[must_use]
    pub fn input_path(&self) -> Option<&Path> {
        self.input_path.as_deref()
    }

    /// Sets an explicit input file path override.
    pub fn set_input_path(&mut self, path: Option<PathBuf>) {
        self.input_path = path;
    }

    /// Returns whether elapsed timings are printed alongside answers.
    #[must_use]
    pub fn show_timing(&self) -> bool {
        self.show_timing
    }

    /// Enables or disables elapsed timing output.
    pub fn set_show_timing(&mut self, show_timing: bool) {
        self.show_timing = show_timing;
    }

    /// Returns whether the caller requested usage help.
    #[must_use]
    pub fn show_help(&self) -> bool {
        self.show_help
    }
}

/// Executes puzzle parsing and solving steps while handling CLI options, timing, and formatted output.
#[derive(Debug)]
pub struct Runner<W> {
    puzzle: PuzzleId,
    options: RunOptions,
    writer: W,
    header_written: bool,
}

impl Runner<io::StdoutLock<'static>> {
    /// Creates a [`Runner`] configured from `std::env::args` writing to locked stdout.
    ///
    /// Returns `Ok(None)` after printing usage text when `-h` or `--help` is passed.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::InvalidArgs`] on unrecognized flags or [`RunnerError::Output`] if writing usage fails.
    pub fn from_env(puzzle: PuzzleId) -> Result<Option<Self>, RunnerError> {
        let options = RunOptions::from_args(env::args().skip(1))?;
        let mut stdout = io::stdout().lock();

        if options.show_help() {
            write_usage(puzzle, &mut stdout)?;
            return Ok(None);
        }

        Ok(Some(Self::new(puzzle, options, stdout)))
    }
}

impl<W> Runner<W>
where
    W: io::Write,
{
    /// Creates a [`Runner`] writing formatted output to `writer`.
    #[must_use]
    pub fn new(puzzle: PuzzleId, options: RunOptions, writer: W) -> Self {
        Self {
            puzzle,
            options,
            writer,
            header_written: false,
        }
    }

    /// Reads the puzzle input from the `--input` override path or the default workspace location, removing empty and whitespace-only lines.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::Input`] if the workspace root cannot be found or the file cannot be read.
    pub fn read_input(&self) -> Result<String, RunnerError> {
        match self.options.input_path() {
            Some(path) => Ok(input::read_input_from(path)?),
            None => Ok(input::read_input(self.puzzle)?),
        }
    }

    /// Times an infallible parser function and prints its elapsed duration when timing is enabled.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::Output`] if writing the header or timing line fails.
    pub fn parse<T, F>(&mut self, parse_fn: F) -> Result<T, RunnerError>
    where
        F: FnOnce() -> T,
    {
        let start = Instant::now();
        let parsed = parse_fn();
        self.write_parse_timing(start.elapsed())?;
        Ok(parsed)
    }

    /// Times a fallible parser function and prints its elapsed duration when timing is enabled.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::Parse`] if `parse_fn` fails, or [`RunnerError::Output`] if writing fails.
    pub fn try_parse<T, E, F>(&mut self, parse_fn: F) -> Result<T, RunnerError>
    where
        E: fmt::Display,
        F: FnOnce() -> Result<T, E>,
    {
        let start = Instant::now();
        let parsed = parse_fn().map_err(|err| RunnerError::Parse {
            message: format!("{err:#}"),
        })?;
        self.write_parse_timing(start.elapsed())?;
        Ok(parsed)
    }

    /// Runs an infallible solver for `part` when selected and writes the formatted answer.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::Output`] if writing the answer fails.
    pub fn part<P, F>(&mut self, part: Part, solve_fn: F) -> Result<(), RunnerError>
    where
        P: fmt::Display,
        F: FnOnce() -> P,
    {
        if !self.options.part().includes(part) {
            return Ok(());
        }

        let start = Instant::now();
        let answer = solve_fn();
        self.write_part_result(part, &answer, start.elapsed())
    }

    /// Runs a fallible solver for `part` when selected and writes the formatted answer.
    ///
    /// # Errors
    ///
    /// Returns [`RunnerError::Solve`] if `solve_fn` fails, or [`RunnerError::Output`] if writing fails.
    pub fn try_part<P, E, F>(&mut self, part: Part, solve_fn: F) -> Result<(), RunnerError>
    where
        P: fmt::Display,
        E: fmt::Display,
        F: FnOnce() -> Result<P, E>,
    {
        if !self.options.part().includes(part) {
            return Ok(());
        }

        let start = Instant::now();
        let answer = solve_fn().map_err(|err| RunnerError::Solve {
            part,
            message: format!("{err:#}"),
        })?;
        self.write_part_result(part, &answer, start.elapsed())
    }

    fn write_header_once(&mut self) -> Result<(), RunnerError> {
        if !self.header_written {
            writeln!(self.writer, "=== Advent of Code {} ===", self.puzzle)
                .map_err(output_error)?;
            self.header_written = true;
        }
        Ok(())
    }

    fn write_parse_timing(&mut self, elapsed: Duration) -> Result<(), RunnerError> {
        self.write_header_once()?;
        if self.options.show_timing() {
            self.write_row("Parse", &"", elapsed)?;
        }
        Ok(())
    }

    fn write_part_result<P>(
        &mut self,
        part: Part,
        answer: &P,
        elapsed: Duration,
    ) -> Result<(), RunnerError>
    where
        P: fmt::Display,
    {
        self.write_header_once()?;
        let label = match part {
            Part::One => "Part 1",
            Part::Two => "Part 2",
        };
        self.write_row(label, answer, elapsed)
    }

    fn write_row<P>(
        &mut self,
        label: &str,
        answer: &P,
        elapsed: Duration,
    ) -> Result<(), RunnerError>
    where
        P: fmt::Display,
    {
        if self.options.show_timing() {
            let answer = answer.to_string();
            writeln!(
                self.writer,
                "{label:<LABEL_WIDTH$}  {answer:<ANSWER_WIDTH$}  {:>TIME_WIDTH$}",
                format_duration(elapsed)
            )
        } else {
            writeln!(self.writer, "{label:<LABEL_WIDTH$}  {answer}")
        }
        .map_err(output_error)
    }
}

/// Column width of the row label, such as `Part 1`.
const LABEL_WIDTH: usize = 6;

/// Column width of the answer, sized to fit any `u64`.
const ANSWER_WIDTH: usize = 20;

/// Column width of the right-aligned elapsed time, the last column.
const TIME_WIDTH: usize = 10;

/// Formats an elapsed duration in a concise human-readable form.
#[must_use]
pub fn format_duration(duration: Duration) -> String {
    format!("{duration:.2?}")
}

fn write_usage<W>(puzzle: PuzzleId, writer: &mut W) -> Result<(), RunnerError>
where
    W: io::Write,
{
    writeln!(
        writer,
        "Usage: {} [--part 1|2|both] [--input <path>] [--timing|--no-timing]",
        puzzle.binary_name()
    )
    .map_err(output_error)
}

fn output_error(source: io::Error) -> RunnerError {
    RunnerError::Output { source }
}

#[cfg(test)]
mod tests;
