// code généré par ia (gemini)

use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let motif = match args.next() {
        Some(texte) if !texte.is_empty() => texte,
        _ => { 
            eprintln!("Usage : cargo run -- \"texte à chercher\"");
            return Ok(());
        }
    };

    let dossier = Path::new("dossier_de_recherche");
    if !dossier.is_dir() {
        eprintln!("Le dossier '{}' est introuvable.", dossier.display());
        return Ok(());
    }

    let mut fichiers_trouves: Vec<String> = Vec::new();

    for entry in fs::read_dir(dossier)? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let file = match File::open(&path) {
            Ok(f) => f,
            Err(err) => {
                eprintln!("Impossible d'ouvrir '{}' : {}", path.display(), err);
                continue;
            }
        };

        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                // Utile si un fichier binaire ou non-UTF-8 se trouve dans le dossier
                Err(_) => continue,
            };

            if line.contains(&motif) {
                let nom = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();

                fichiers_trouves.push(nom);
                break; // Passe directement au prochain fichier
            }
        }
    }

    if fichiers_trouves.is_empty() {
        println!("Aucun fichier ne contient \"{}\".", motif);
    } else {
        println!("Fichiers contenant \"{}\" :", motif);
        for fichier in fichiers_trouves {
            println!("- {}", fichier);
        }
    }

    Ok(())
}