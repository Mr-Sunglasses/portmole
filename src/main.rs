mod app;
mod kill;
mod list;
mod logo;
mod ports;
mod ui;

use std::{
    collections::BTreeSet,
    io::{self, IsTerminal, Write},
    process::ExitCode,
    time::Duration,
};

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};

use crate::{
    app::App,
    kill::Target,
    ports::{PortEntry, PortRange, ProtocolFilter, Scanner},
};

/// A tiny (and pretty) program for viewing + killing ports.
///
/// Without a command, opens an interactive view of all occupied ports.
#[derive(Parser)]
#[command(version, bin_name = "mole", args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Start with this filter, e.g. a port or process name
    filter: Vec<String>,

    #[command(flatten)]
    protocol: ProtocolArgs,

    /// Seconds between refreshes
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u64).range(1..=3600))]
    interval: u64,

    /// Keep the mole still
    #[arg(long)]
    no_animation: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Print occupied ports; exits with 1 if there are none
    #[command(visible_alias = "ls")]
    List {
        /// Only these ports or ranges, e.g. 3000 or 8000-8100
        ports: Vec<PortRange>,

        #[command(flatten)]
        protocol: ProtocolArgs,

        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Kill whatever occupies the given ports
    Kill {
        /// Ports or ranges, e.g. 3000 or 8000-8100
        #[arg(required = true)]
        ports: Vec<PortRange>,

        #[command(flatten)]
        protocol: ProtocolArgs,

        /// Kill immediately instead of asking the process to exit
        #[arg(short, long)]
        force: bool,

        /// Do not ask for confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Args)]
struct ProtocolArgs {
    /// Only TCP ports
    #[arg(short, long, conflicts_with = "udp")]
    tcp: bool,

    /// Only UDP ports
    #[arg(short, long)]
    udp: bool,
}

impl ProtocolArgs {
    fn filter(&self) -> ProtocolFilter {
        match (self.tcp, self.udp) {
            (true, _) => ProtocolFilter::Tcp,
            (_, true) => ProtocolFilter::Udp,
            _ => ProtocolFilter::All,
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("mole: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let mut scanner = Scanner::new()?;
    match cli.command {
        Some(Command::List {
            ports,
            protocol,
            json,
        }) => {
            let mut entries = scanner.scan()?;
            entries.retain(|entry| is_wanted(entry, &ports, &protocol));
            print_entries(&entries, json)
        }
        Some(Command::Kill {
            ports,
            protocol,
            force,
            yes,
        }) => kill_ports(&mut scanner, &ports, &protocol, force, yes),
        None => {
            let filter = cli.filter.join(" ");
            let protocol = cli.protocol.filter();
            if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
                let mut entries = scanner.scan()?;
                entries.retain(|e| protocol.matches(e.protocol) && e.matches(&filter));
                return print_entries(&entries, false);
            }
            let mut terminal = ratatui::try_init()?;
            let interval = Duration::from_secs(cli.interval);
            let result = App::new(filter, protocol, !cli.no_animation).run(
                &mut terminal,
                &mut scanner,
                interval,
            );
            ratatui::restore();
            result.map(|()| ExitCode::SUCCESS)
        }
    }
}

fn is_wanted(entry: &PortEntry, ports: &[PortRange], protocol: &ProtocolArgs) -> bool {
    protocol.filter().matches(entry.protocol)
        && (ports.is_empty() || ports.iter().any(|range| range.contains(entry.port)))
}

fn print_entries(entries: &[PortEntry], json: bool) -> Result<ExitCode> {
    if json {
        list::print_json(entries)?;
    } else if entries.is_empty() {
        eprintln!("No occupied ports found");
    } else {
        list::print_table(entries)?;
    }
    Ok(if entries.is_empty() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn kill_ports(
    scanner: &mut Scanner,
    ports: &[PortRange],
    protocol: &ProtocolArgs,
    force: bool,
    yes: bool,
) -> Result<ExitCode> {
    let entries = scanner.scan()?;
    let mut ok = true;
    for range in ports {
        if !entries
            .iter()
            .any(|entry| is_wanted(entry, &[*range], protocol))
        {
            eprintln!("Nothing is using port {range}");
            ok = false;
        }
    }

    let mut targets: Vec<Target> = Vec::new();
    let mut hidden = BTreeSet::new();
    for entry in entries.iter().filter(|e| is_wanted(e, ports, protocol)) {
        match Target::new(entry, &entries) {
            Some(target) if targets.contains(&target) => {}
            Some(target) => targets.push(target),
            None => {
                hidden.insert(format!(
                    "{} port {} belongs to {}, try again with elevated privileges",
                    entry.protocol,
                    entry.port,
                    entry.user.as_deref().unwrap_or("another user"),
                ));
            }
        }
    }
    // A set, because a port open on both IPv4 and IPv6 shows up twice.
    for message in &hidden {
        eprintln!("{message}");
        ok = false;
    }

    for target in targets {
        let description = format!(
            "{} (PID {}, {})",
            target.name,
            target.pid,
            target.ports.join(", ")
        );
        if !yes && !confirm(&format!("Kill {description}?"))? {
            println!("Skipped {description}");
            ok = false;
            continue;
        }
        if let Err(error) = scanner.kill(&target, force) {
            eprintln!("{error}");
            ok = false;
        } else if scanner.wait_for_exit(&target) {
            println!("Killed {description}");
        } else {
            let hint = if force { "" } else { ", try --force" };
            eprintln!("{description} is still running{hint}");
            ok = false;
        }
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn confirm(question: &str) -> Result<bool> {
    if !io::stdin().is_terminal() {
        bail!("cannot ask for confirmation without a terminal, pass --yes to kill anyway");
    }
    print!("{question} [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}
