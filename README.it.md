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
- **Riga di comando ed Esplora file di Windows**: `proziphl --extract-here
  ARCHIVIO` estrae in una nuova cartella accanto all'archivio senza sostituire
  nulla, `proziphl --extract-to ARCHIVIO` lo apre con la finestra di
  estrazione pronta per scegliere la cartella, `proziphl --compress
  PERCORSI...` avvia un nuovo archivio con quegli elementi, `proziphl
  --compress-zip PERCORSI...` ne crea subito uno ZIP accanto al primo
  elemento (con il suo nome, o con quello della sua cartella se gli elementi
  sono più di uno, aggiungendo " (2)", " (3)"... invece di sostituire un file
  esistente); `--destination
  CARTELLA` fa usare alle due opzioni di estrazione `CARTELLA` al posto della
  cartella dell'archivio. L'installer per
  Windows può aggiungere le voci *Apri con*, del menu contestuale (*Apri*,
  *Estrai qui*, *Estrai in…*) e di *Invia a* (*Nuovo archivio*, *Comprimi in
  ZIP*), senza mai cambiare i
  programmi predefiniti (testato nella CI, non ancora su macchine reali
  Windows 10/11).
- **Menu contestuale di Dolphin (KDE)** (pacchetti Linux `.deb`, `.rpm` e
  Arch): *Azioni → Estrai qui in una nuova cartella (ProZipHL)* ed *Estrai
  in… (ProZipHL)* su un singolo archivio, *Nuovo archivio con ProZipHL* e
  *Comprimi in ZIP (ProZipHL)* su qualsiasi selezione di file e cartelle. Provato in Dolphin 22.12 (Plasma 5,
  Debian 12) e nel Dolphin di Fedora 43 (Plasma 6) su un display virtuale;
  non ancora su un desktop KDE reale.
- **Menu contestuale di Nemo** (Cinnamon, Linux Mint; stessi pacchetti):
  *Estrai qui in una nuova cartella (ProZipHL)* ed *Estrai in… (ProZipHL)* su
  un singolo archivio, *Nuovo archivio con ProZipHL* e *Comprimi in ZIP
  (ProZipHL)* su qualsiasi selezione.
  Provato in Nemo 5.6.4 (Debian 12) e Nemo 6.4.5 (Fedora 43) su un display
  virtuale, anche con nomi contenenti spazi, accenti, virgolette e `$`; non
  ancora su un desktop Cinnamon reale.
- **Menu contestuale di File di GNOME (Nautilus)** (stessi pacchetti; serve
  il pacchetto facoltativo *nautilus-python*: `python3-nautilus` su
  Debian/Ubuntu, `nautilus-python` su Fedora, `python-nautilus` su Arch): le
  stesse quattro voci, in italiano o in inglese secondo la lingua del sistema.
  Provato in Nautilus 49.6 (Fedora 43) su un display virtuale, anche con un
  nome contenente virgolette, `$` e apici inversi; caricato con le interfacce
  per estensioni più vecchie di Nautilus 42 (Ubuntu 22.04) e 43 (Debian 12)
  senza aprire Nautilus; non ancora su un desktop GNOME reale.
- **Menu contestuale di Thunar** (Xfce; stessi pacchetti; serve il pacchetto
  facoltativo *thunar-archive-plugin* e ProZipHL come applicazione
  predefinita per quel tipo di archivio): le voci di Thunar *Estrai qui*,
  *Estrai in…* e *Crea archivio…* avviano ProZipHL. *Estrai qui* usa una
  nuova cartella con il nome dell'archivio e non sostituisce mai i file.
  Provato in Thunar 4.20.9 con thunar-archive-plugin 0.6.0 (Fedora 43) su un
  display virtuale: tutte e tre le voci, con il programma reale che ha
  estratto un archivio dal nome accentato. La voce *Estrai qui* del
  trascinamento è gestita dallo script e dai suoi test, ma non è comparsa in
  quella prova; non ancora provato su un desktop Xfce reale.

Le voci del file manager non sono disponibili nell'AppImage e nel Flatpak,
che non possono aggiungerle.

ProZipHL funziona solo in locale: niente telemetria, aggiornamenti remoti o
servizi in background.

## Sicurezza dell'estrazione

Ogni protezione qui sotto è coperta da test automatici (eseguiti su Linux e in
CI):

- le voci non vengono mai scritte fuori dalla cartella scelta (percorsi con
  `../`, percorsi assoluti, prefissi di unità e nomi riservati di Windows
  vengono saltati);
- i collegamenti simbolici già presenti nella destinazione non vengono seguiti,
  e collegamenti o file speciali contenuti nell'archivio non vengono estratti
  (verificato anche con archivi TAR ostili: nomi con `../` e assoluti, un
  collegamento simbolico seguito da un file scritto «attraverso» di esso, hard
  link verso file fuori e dentro la destinazione);
- i file esistenti vengono conservati a meno che si scelga «Sostituisci»; ogni
  file viene scritto prima in un file temporaneo e solo dopo spostato al suo
  posto;
- **limiti contro le decompression bomb**: l'estrazione si ferma con un errore,
  eliminando il file scritto a metà, se dovesse scrivere più di 1 TiB, se i
  byte scritti superano di 10.000 volte la dimensione dell'archivio (controllo
  attivo dopo il primo GiB) o se l'archivio contiene più di 1.000.000 di voci.
  Le dimensioni sono contate sui dati realmente decompressi, non su quelle
  dichiarate nell'archivio. I file completati prima dell'arresto restano;
- **spazio libero su disco**: l'estrazione lascia sempre almeno 256 MiB liberi
  sull'unità di destinazione. Prima di ogni file ProZipHL controlla che la sua
  dimensione dichiarata ci stia e, durante la scrittura, ricontrolla lo spazio
  realmente rimasto ogni 32 MiB (così vengono intercettate anche dimensioni
  falsificate o altri programmi che riempiono il disco). Se lo spazio finisce
  si ferma con un errore ed elimina il file scritto a metà. Implementato su
  Linux/Unix e Windows; il codice per Windows è compilato e testato solo dalla
  CI, non ancora su macchine reali Windows 10/11;
- **limiti modificabili**: la finestra «Estrai» ha una sezione chiusa
  «Limiti di sicurezza» in cui, per un archivio affidabile, si possono
  cambiare i quattro valori qui sopra: dimensione massima estratta
  (1 GiB-64 TiB), rapporto di compressione massimo (100:1-1.000.000:1), numero
  massimo di voci (1.000-10.000.000) e spazio libero da lasciare
  (0 MiB-1 TiB). I valori fuori da questi intervalli vengono riportati al loro
  interno, quindi nessuna scelta disattiva una protezione. I valori restano
  validi fino alla chiusura del programma e non vengono mai salvati su disco;
  «Estrai qui» dal file manager usa sempre i valori predefiniti. Quando
  un'estrazione si ferma per un limite, il messaggio di errore indica dove
  cambiarlo.

## Formati supportati

| Formato | Sfoglia / estrai | Crea | Modifica | Password |
| --- | --- | --- | --- | --- |
| ZIP | Sì (testato) | Sì (testato) | Sì (testato) | AES-256 in creazione e lettura (testato) |
| 7Z | Sì (testato) | Sì (testato) | Sì (testato) | Non supportata |
| RAR (v4/v5) | Sola lettura, tramite libarchive (non ancora coperto da test) | No | No | No |
| TAR, TAR.GZ/BZ2/XZ/ZST | Tramite libarchive; gli archivi TAR ostili sono coperti dai test di sicurezza dell'estrazione, l'elenco e l'estrazione ordinari non ancora (vedi #5) | No | No | — |
| Flussi singoli GZ, BZ2, XZ, ZST | Sì (testato); il file prende il nome dell'archivio (`note.txt.gz` → `note.txt`) | No | No | — |
| Flussi singoli LZ4 | Tramite libarchive (non ancora coperto da test) | No | No | — |
| ISO 9660 (con nomi Rock Ridge / Joliet), CPIO (newc), AR | Sì (testato) | No | No | — |
| CAB, LZH | Tramite libarchive (non ancora coperto da test) | No | No | — |

«Testato» significa coperto dai test automatici su Linux. Gli archivi di prova
dei formati in sola lettura vengono scritti durante i test da libarchive
stessa, non dai programmi che di solito producono quei file. I formati «tramite
libarchive» dipendono dalla versione di libarchive installata nel sistema.
Archivi multivolume e autoestraenti non sono ancora supportati.

## Stato delle piattaforme

| Piattaforma | Stato |
| --- | --- |
| Linux x86_64 (famiglia Debian/Ubuntu) | Compilazione e test unitari superati nella CI (`ubuntu-latest`); il pacchetto `.deb` viene generato dalla CI. Interfaccia non ancora verificata su macchine reali per ogni distribuzione. |
| Fedora (e distribuzioni basate su RPM) | Test unitari superati nella CI in un container `fedora:43` (libarchive 3.8); lì viene generato il pacchetto `.rpm`, installato, avviato una volta su un display virtuale (Xvfb) e rimosso. Non ancora verificato su desktop Fedora reali; altre distribuzioni RPM (openSUSE, cloni di RHEL) non testate. |
| Arch Linux | Test unitari superati nella CI in un container `archlinux:base-devel` (eseguiti da `makepkg` in `check()`); lì viene generato il pacchetto da `packaging/arch/PKGBUILD`, installato con `pacman`, avviato una volta su un display virtuale (Xvfb) e rimosso. Non ancora verificato su desktop Arch reali; non ancora pubblicato nell'AUR. Derivate (Manjaro, EndeavourOS) non testate. |
| AppImage (x86_64, qualsiasi distribuzione con glibc 2.35 o successiva) | Generata nella CI in un container `ubuntu:22.04` con libarchive e le sue librerie incluse; nella CI viene ispezionata e poi apre un archivio ZIP di prova e disegna la finestra su un display virtuale (Xvfb, rendering software) nei container `debian:12`, `fedora:43` e `archlinux:latest`. Non ancora verificata su desktop reali; non firmata; nessun aggiornamento integrato. La libarchive inclusa è quella di Ubuntu 22.04 (3.6.0 con le correzioni di sicurezza di Ubuntu) e riceve correzioni solo con una nuova AppImage di ProZipHL. |
| Flatpak (x86_64, qualsiasi distribuzione con Flatpak) | Generato nella CI in un container `fedora:43` privilegiato sul runtime Freedesktop 26.08 (che fornisce libarchive), con i test eseguiti dentro la sandbox di compilazione; il pacchetto viene poi installato, ne vengono controllati i permessi (nessun accesso alla rete), apre un archivio ZIP di prova e disegna la finestra su un display virtuale (Xvfb, rendering software), e infine viene rimosso. Non ancora verificato su desktop reali; non presente su Flathub; non firmato. |
| Altre distribuzioni | Non ancora verificate. La compilazione dai sorgenti dovrebbe funzionare con libarchive installata. |
| Windows 10/11 x64 | Compilazione e test nella CI su `windows-latest` (Windows Server): test, installer NSIS, ZIP portable, installazione silenziosa, le voci di registro di *Apri con* / menu contestuale / *Invia a*, un avvio del programma, *Estrai in…* ed *Estrai qui* su uno ZIP di prova e disinstallazione. **Non ancora verificato su macchine reali con Windows 10 o 11.** Vedi [docs/install-windows.it.md](docs/install-windows.it.md). |
| macOS, Windows ARM64 | Non ancora supportati. |

Gli eseguibili **non sono firmati digitalmente**.

## Installazione (Debian / Ubuntu / Pop!_OS)

Scarica `proziphl_1.0.1_amd64.deb` dalla pagina [Releases](../../releases) e
installalo:

```bash
sudo apt install ./proziphl_1.0.1_amd64.deb
```

## Installazione (Fedora)

Il pacchetto `.rpm` viene generato dalla CI e sarà allegato a partire dalla
prossima release (`proziphl-<versione>-1.x86_64.rpm`; la release 1.0.1 non lo
include). Si installa con:

```bash
sudo dnf install ./proziphl-<versione>-1.x86_64.rpm
```

Non è firmato, quindi `dnf` lo installa come file locale senza verifica GPG.

## Installazione (Arch Linux)

ProZipHL non è ancora nell'AUR. Puoi compilare e installare la release
pubblicata con il PKGBUILD di questo repository (scarica i sorgenti della
release da GitHub, ne controlla lo SHA-256 ed esegue i test):

```bash
git clone https://github.com/hackinglabs-stack/proziphl.git
cd proziphl/packaging/arch
makepkg -si
```

## Installazione (AppImage, qualsiasi distribuzione)

L'AppImage viene generata dalla CI e sarà allegata a partire dalla prossima
release (`ProZipHL-<versione>-x86_64.AppImage`; la release 1.0.1 non la
contiene). Non richiede installazione né diritti di amministratore:

```bash
chmod +x ProZipHL-<versione>-x86_64.AppImage
./ProZipHL-<versione>-x86_64.AppImage
```

Richiede FUSE (il pacchetto `fuse3` o `fuse` con `fusermount`, già presente
nella maggior parte dei desktop; `libfuse2` non serve); senza FUSE avviala con
`--appimage-extract-and-run`. Usa OpenGL, X11/Wayland e
la libreria C del sistema e non si aggiorna da sola: per aggiornarla scarica la
nuova versione. Non è firmata.

## Installazione (Flatpak, qualsiasi distribuzione)

Il pacchetto Flatpak viene generato dalla CI e sarà allegato a partire dalla
prossima release (`ProZipHL-<versione>-x86_64.flatpak`; la release 1.0.1 non
lo contiene). ProZipHL non è ancora su Flathub. Installa il pacchetto per il
tuo utente (Flatpak scarica da Flathub il runtime Freedesktop 26.08 se manca)
e avvialo:

```bash
flatpak install --user ./ProZipHL-<versione>-x86_64.flatpak
flatpak run it.hackinglabs.ProZipHL
```

L'applicazione non ha accesso alla rete (ProZipHL non ne ha mai bisogno) e
può leggere e scrivere nella cartella home; gli altri percorsi si aprono dalla
finestra di selezione dei file. Si aggiorna solo installando un pacchetto più
recente. Non è firmato.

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

Per creare il pacchetto `.rpm` su Fedora (serve anche `rpm-build`;
`packaging/test-rpm.sh` poi lo installa, lo avvia e lo rimuove ed è pensato
per una macchina o un container usa e getta):

```bash
packaging/build-rpm.sh
```

Per creare un pacchetto Arch Linux dal codice attuale invece che dalla release
(`makepkg` va eseguito da utente normale; `packaging/test-arch.sh` poi lo
installa, lo avvia e lo rimuove da root ed è pensato per una macchina o un
container usa e getta):

```bash
packaging/build-arch.sh
```

Per creare l'AppImage (`packaging/build-appimage.sh`; pensato per Ubuntu
22.04, così il risultato funziona anche su distribuzioni meno recenti; scarica
le versioni fissate di `linuxdeploy`, `appimagetool` e del runtime AppImage e
ne controlla lo SHA-256; `packaging/test-appimage.sh` poi la ispeziona e apre
con essa un archivio di prova su un display virtuale):

```bash
packaging/build-appimage.sh
```

Per creare il pacchetto Flatpak (`packaging/build-flatpak.sh`; richiede
`flatpak`, `flatpak-builder` e `cargo` e installa da Flathub, se mancano, il
runtime Freedesktop 26.08, l'SDK e l'estensione Rust dell'SDK; le dipendenze
vengono prima copiate in locale da `Cargo.lock`, così la compilazione avviene
senza rete dentro la sandbox di Flatpak; `packaging/test-flatpak.sh` poi lo
installa, ne controlla i permessi, apre un archivio di prova su un display
virtuale e lo rimuove):

```bash
packaging/build-flatpak.sh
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
- [@vashisht-k](https://github.com/vashisht-k) — test di verifica degli archivi danneggiati ([#11](https://github.com/hackinglabs-stack/proziphl/pull/11), [#22](https://github.com/hackinglabs-stack/proziphl/pull/22))

## Licenza

MIT, vedi [LICENSE](LICENSE). Le licenze delle dipendenze di terze parti
incluse vengono raccolte nei pacchetti da `packaging/notices.py`.
