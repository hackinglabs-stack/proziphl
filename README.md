# ProZipHL

Gestore di archivi desktop per Linux (e Windows), scritto in Rust con [egui/eframe](https://github.com/emilk/egui) e [libarchive](https://libarchive.org/).

![ProZipHL](shots/now.png)

## Funzioni

- **Aprire e sfogliare** archivi ZIP, 7Z, RAR, ISO, GZ, LZH e gli altri formati letti da libarchive, con navigazione a cartelle, filtro e selezione.
- **Comprimere** file e cartelle in ZIP o 7Z, con livello di compressione selezionabile e password AES-256 per ZIP.
- **Estrarre** tutto o solo la selezione, mantenendo la struttura, con sottocartella opzionale e scelta tra «Salta» e «Sostituisci».
- **Verificare** l'integrità di un archivio senza estrarlo su disco.
- **Modificare** archivi ZIP e 7Z aggiungendo o rimuovendo elementi; l'archivio viene sostituito solo dopo una scrittura riuscita.

Funziona solo in locale: niente telemetria, aggiornamenti remoti o servizi in background.

## Installazione (Debian / Ubuntu / Pop!_OS)

Scarica `proziphl_1.0.0_amd64.deb` dalla pagina [Releases](../../releases) e installalo:

```bash
sudo apt install ./proziphl_1.0.0_amd64.deb
```

## Compilare dai sorgenti

Servono Rust (edizione 2024) e le librerie di sviluppo di libarchive:

```bash
sudo apt install libarchive-dev
cargo build --release
./target/release/proziphl
```

Per creare il pacchetto `.deb`:

```bash
packaging/build-deb.sh
```

Il pacchetto viene scritto in `dist/`. Per Windows c'è `packaging/build-windows.sh` (richiede MinGW e NSIS).

## Licenza

MIT, vedi [LICENSE](LICENSE).
