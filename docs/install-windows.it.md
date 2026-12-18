# Installare ProZipHL su Windows 10 e 11

*Read in English: [install-windows.md](install-windows.md)*

> **Stato — leggere prima di tutto.** La build per Windows è nuova. Viene
> compilata e provata automaticamente sul runner `windows-latest` di GitHub
> (Windows Server): test unitari, installazione silenziosa, un avvio del
> programma e disinstallazione silenziosa. **Non è ancora stata verificata su
> macchine reali con Windows 10 o Windows 11.** Le segnalazioni sono molto
> gradite: usate il
> [modulo di test report](https://github.com/hackinglabs-stack/proziphl/issues/new/choose).
>
> L'installer e il programma **non sono firmati digitalmente**.

## Requisiti

- Windows 11 (o Windows 10) a 64 bit, processore x64. Windows su ARM non è
  ancora supportato.
- Nessun diritto di amministratore: ProZipHL si installa solo per l'utente
  corrente.
- Un driver grafico con OpenGL 2.0 o superiore (lo hanno tutti i normali
  driver per PC fissi e portatili).

## Quale file scaricare

Ci sono due pacchetti per Windows, con lo stesso programma.

| File | Quando usarlo |
| --- | --- |
| `ProZipHL-<versione>-Setup-Windows-x64.exe` | Per una normale installazione con voce nel menu Start e programma di disinstallazione. |
| `ProZipHL-<versione>-Portable-Windows-x64.zip` | Per usare ProZipHL da una cartella o da una chiavetta USB senza installarlo. |

Dove trovarli:

- **Release** — la pagina [Releases](https://github.com/hackinglabs-stack/proziphl/releases),
  La versione 1.0.1 è la prima release con i file per Windows; la 1.0.0
  contiene solo il pacchetto Debian.
- **Build di prova** — ogni esecuzione della CI su `main` produce entrambi i
  file. Aprite il
  [workflow CI](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml),
  scegliete un'esecuzione verde e scaricate l'artifact `proziphl-windows`
  (serve l'accesso a GitHub). È uno ZIP che contiene l'installer, lo ZIP
  portable e uno screenshot fatto durante il test.

## Installare con l'installer

1. Avviate `ProZipHL-<versione>-Setup-Windows-x64.exe`.
2. **Microsoft Defender SmartScreen** probabilmente mostrerà *"PC protetto da
   Windows"*, perché l'installer è nuovo e non firmato. Se l'avete scaricato da
   questo repository, fate clic su **Ulteriori informazioni** e poi su
   **Esegui comunque**.
3. Scegliete la lingua dell'installer (Italiano o English).
4. Accettate la licenza MIT.
5. Scegliete i componenti:
   - **ProZipHL** (obbligatorio) — programma e collegamento nel menu Start;
   - **Collegamento sul desktop** — facoltativo, non selezionato di serie.
6. Tenete la cartella proposta, `%LOCALAPPDATA%\Programs\ProZipHL`, oppure
   sceglietene un'altra, poi fate clic su **Installa**.
7. Alla fine potete avviare subito ProZipHL.

L'installer scrive soltanto:

- la cartella del programma (`ProZipHL.exe`, le DLL di libarchive, la cartella
  `Licenze` con le licenze di terze parti, il programma di disinstallazione
  `Rimuovi-ProZipHL.exe`);
- `ProZipHL.lnk` nel vostro menu Start e, se lo avete scelto, sul desktop;
- la voce di disinstallazione in
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\ProZipHL` e la
  lingua scelta per l'installer in `HKCU\Software\Hacking Labs\ProZipHL`.

Non installa servizi, attività pianificate o controlli di aggiornamento e non
modifica le associazioni dei file.

### Aggiornare

Avviate l'installer della nuova versione: installa nella cartella
dell'installazione esistente. Chiudete prima ProZipHL: se il programma è
aperto, l'installer si ferma con un messaggio.

### Installazione silenziosa (amministratori IT)

```bat
ProZipHL-<versione>-Setup-Windows-x64.exe /S
ProZipHL-<versione>-Setup-Windows-x64.exe /S /D=C:\Strumenti\ProZipHL
```

`/D=` deve essere l'ultimo argomento e non va tra virgolette, anche se il
percorso contiene spazi. L'installazione silenziosa usa l'italiano e non crea
il collegamento sul desktop.

## Disinstallare

- **Impostazioni → App → App installate → ProZipHL → Disinstalla**, oppure
- avviate `Rimuovi-ProZipHL.exe` nella cartella di installazione (`/S` per una
  disinstallazione silenziosa).

La disinstallazione rimuove i file installati, i collegamenti e le voci di
registro. I file che avete salvato voi nella cartella di installazione vengono
conservati, e in quel caso resta anche la cartella. Archivi e file estratti in
altre posizioni non vengono mai toccati.

## Versione portable

1. Clic destro sullo ZIP → **Proprietà** → se in basso c'è la casella
   **Annulla blocco**, selezionatela e fate clic su **OK**. Così SmartScreen
   non avvisa per ogni file.
2. Estraete lo ZIP (clic destro → **Estrai tutto…**).
3. Avviate `ProZipHL\ProZipHL.exe`.

Tenete `ProZipHL.exe` e i file `.dll` insieme nella stessa cartella. La
versione portable non scrive nulla nel registro; per rimuoverla basta
cancellare la cartella.

## Limiti noti su Windows

- Non ci sono ancora associazioni dei file né il menu contestuale di Esplora
  file (*Comprimi* / *Estrai*): aprite gli archivi da ProZipHL o trascinateli
  sulla sua finestra.
- L'interfaccia è solo in italiano; l'inglese è previsto.
- Non firmato: gli avvisi di SmartScreen sono attesi finché l'associazione non
  avrà un certificato di firma del codice.
- Vedete la [tabella dei formati](../README.it.md#formati-supportati): i
  formati indicati "tramite libarchive" non sono ancora coperti da test
  automatici.

## Compilare i pacchetti Windows

`packaging/build-windows.sh` scrive entrambi i file in `dist/`.

**Su Windows, con [MSYS2](https://www.msys2.org/)** (nella shell *MSYS2
MINGW64*, con [rustup](https://rustup.rs/) installato su Windows e nel `PATH`):

```bash
pacman -S --needed mingw-w64-x86_64-gcc mingw-w64-x86_64-binutils \
  mingw-w64-x86_64-libarchive mingw-w64-x86_64-nsis mingw-w64-x86_64-python
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
MINGW_OBJDUMP=objdump MINGW_WINDRES=windres packaging/build-windows.sh
```

**Su Linux** (compilazione incrociata), con MinGW-w64, NSIS, Python 3 e il
pacchetto MSYS2 `mingw-w64-x86_64-libarchive` con le sue dipendenze estratti
in una cartella (per esempio `$HOME/mingw64`):

```bash
sudo apt install gcc-mingw-w64-x86-64 nsis python3
rustup target add x86_64-pc-windows-gnu
MINGW_PREFIX=$HOME/mingw64 packaging/build-windows.sh
```

Il job CI `Windows (tests, installer, portable ZIP)` in
`.github/workflows/ci.yml` è il riferimento per questi passaggi.
