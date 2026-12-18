# ProZipHL

[![CI](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml/badge.svg)](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml)
[![Licenza: MIT](https://img.shields.io/badge/licenza-MIT-blue.svg)](LICENSE)

*Read in English: [README.md](README.md)*

ProZipHL è un gestore di archivi desktop open source scritto in Rust, basato su
[egui/eframe](https://github.com/emilk/egui) e
[libarchive](https://libarchive.org/). È sviluppato da Hacking Labs APS.

> **CERCHIAMO TESTER E SVILUPPATORI!** Aiutaci a sviluppare ProZipHL, un
> gestore di archivi open source realizzato in Rust. Cerchiamo utenti Linux e
> Windows, sviluppatori e collaboratori disponibili a testare il software,
> segnalare problemi e contribuire alla sua crescita.
> Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e le
> [good first issue](https://github.com/hackinglabs-stack/proziphl/labels/good%20first%20issue).

![ProZipHL](shots/now.png)

## Funzioni

- **Aprire e sfogliare** archivi con navigazione a cartelle, filtro e selezione.
- **Comprimere** file e cartelle in ZIP o 7Z, con livello di compressione
  selezionabile e password AES-256 facoltativa per ZIP.
- **Estrarre** tutto o solo la selezione, mantenendo la struttura, con
  sottocartella facoltativa e scelta tra «Salta» (predefinito) e «Sostituisci»
  per i file già presenti.
- **Verificare** l'integrità di un archivio senza scrivere nulla su disco.
- **Modificare** archivi ZIP e 7Z aggiungendo o rimuovendo elementi; l'archivio
  originale viene sostituito solo dopo una scrittura riuscita.
- **Anteprima** dei file di testo UTF-8 contenuti nell'archivio (primi 256 KiB).

ProZipHL funziona solo in locale: niente telemetria, aggiornamenti remoti o
servizi in background.

## Formati supportati

| Formato | Sfoglia / estrai | Crea | Modifica | Password |
| --- | --- | --- | --- | --- |
| ZIP | Sì (testato) | Sì (testato) | Sì (testato) | AES-256 in creazione e lettura (testato) |
| 7Z | Sì (testato) | Sì (testato) | Sì (testato) | Non supportata |
| RAR (v4/v5) | Sola lettura, tramite libarchive (non ancora coperto da test) | No | No | No |
| TAR, TAR.GZ/BZ2/XZ/ZST | Tramite libarchive (non ancora coperto da test) | No | No | — |
| Flussi singoli GZ, BZ2, XZ, ZST, LZ4 | Tramite libarchive (non ancora coperto da test) | No | No | — |
| ISO 9660, CAB, LZH, CPIO, AR | Tramite libarchive (non ancora coperto da test) | No | No | — |

«Testato» significa coperto dai test automatici su Linux. I formati «tramite
libarchive» dipendono dalla versione di libarchive installata nel sistema.
Archivi multivolume e autoestraenti non sono ancora supportati.

## Stato delle piattaforme

| Piattaforma | Stato |
| --- | --- |
| Linux x86_64 (famiglia Debian/Ubuntu) | Compilazione e test unitari superati nella CI (`ubuntu-latest`); il pacchetto `.deb` viene generato dalla CI. Interfaccia non ancora verificata su macchine reali per ogni distribuzione. |
| Fedora, Arch Linux, altre distribuzioni | Non ancora verificate. La compilazione dai sorgenti dovrebbe funzionare con libarchive installata. |
| Windows 10/11 x64 | Compilazione e test nella CI su `windows-latest` (Windows Server): test, installer NSIS, ZIP portable, installazione silenziosa, un avvio del programma e disinstallazione. **Non ancora verificato su macchine reali con Windows 10 o 11.** Vedi [docs/install-windows.it.md](docs/install-windows.it.md). |
| macOS, Windows ARM64 | Non ancora supportati. |

Gli eseguibili **non sono firmati digitalmente**.

## Installazione (Debian / Ubuntu / Pop!_OS)

Scarica `proziphl_1.0.1_amd64.deb` dalla pagina [Releases](../../releases) e
installalo:

```bash
sudo apt install ./proziphl_1.0.1_amd64.deb
```

## Installazione (Windows 10/11)

Vedi la [guida all'installazione su Windows](docs/install-windows.it.md):
installer (`ProZipHL-<versione>-Setup-Windows-x64.exe`, per il solo utente,
senza diritti di amministratore) oppure ZIP portable. Nessuno dei due è ancora
firmato: è normale un avviso di SmartScreen.

## Compilare dai sorgenti

Servono Rust (edizione 2024, Rust 1.89 o successivo) e i file di sviluppo di
libarchive:

```bash
sudo apt install libarchive-dev        # Debian / Ubuntu
sudo dnf install libarchive-devel      # Fedora
sudo pacman -S libarchive              # Arch Linux
cargo build --release
./target/release/proziphl
```

Per creare il pacchetto `.deb` (scritto in `dist/`):

```bash
packaging/build-deb.sh
```

Per Windows, `packaging/build-windows.sh` crea l'installer e lo ZIP portable
(MSYS2 o MinGW-w64, libarchive per MinGW, NSIS); vedi
[docs/install-windows.it.md](docs/install-windows.it.md#compilare-i-pacchetti-windows).

## Contribuire

I contributi sono benvenuti! Leggi [CONTRIBUTING.md](CONTRIBUTING.md), il
[codice di condotta](CODE_OF_CONDUCT.md) e la
[politica di sicurezza](SECURITY.md). Il piano per le prossime versioni è in
[ROADMAP.md](ROADMAP.md) e le modifiche sono elencate in
[CHANGELOG.md](CHANGELOG.md).

### Collaboratori

- Hacking Labs APS — proprietario e maintainer del progetto

## Licenza

MIT, vedi [LICENSE](LICENSE). Le licenze delle dipendenze di terze parti
incluse vengono raccolte nei pacchetti da `packaging/notices.py`.
