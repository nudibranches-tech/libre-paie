//! Binaire `libre-paie` : point d'entrée unique (serveur, ligne de commande, worker).

mod cli;
mod serveur;

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    cli::execute(&args, &mut std::io::stdout(), &mut std::io::stderr())
}
