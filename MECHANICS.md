# Comportamento di ProZipHL

Le evidenze provengono dall'analisi statica dell'installatore e del programma Windows che contiene. I sottoindicati indirizzi appartengono ad ArcPro.exe, salvo dove indicato diversamente.

| Funzione | Evidenza originale | Comportamento di ProZipHL |
| --- | --- | --- |
| Aprire e sfogliare | `0x485db0` mostra ZIP, 7Z, RAR, ISO, GZ e LZH tra i formati del selettore e consente di scegliere qualsiasi file. | Riconoscimento in base al contenuto. Consultazione a cartelle, filtro e selezione delle voci. I formati leggibili dipendono da libarchive. |
| Comprimere | `0x436e10` tratta ZIP e 7Z come formati di scrittura. `0x4af490` e `0x4bce80` leggono formato e livello dal profilo, oltre a opzioni avanzate come dimensione del volume, password e intestazione cifrata. | ZIP e 7Z, con livello di compressione selezionabile. ZIP è la scelta iniziale. I livelli 0, 3, 5, 9 sono valori adottati per questo rifacimento dopo aver controllato le routine del profilo; la corrispondenza esatta con i valori iniziali dell'originale non è verificata. La password in scrittura usa AES-256 per ZIP. |
| Estrarre | `0x447190` legge `OverWrite`, `ExtractToSubFolder` ed `ExtractPathMode`; `0x446fe0` legge la preferenza di sovrascrittura. | Estrae tutto o la selezione. Conserva la struttura, consente la sottocartella e offre «Salta» o «Sostituisci». Parte da «Salta» per proteggere i file esistenti. |
| Verificare | `0x4d41e0` registra i messaggi e il comando del test. | Legge integralmente il contenuto per verificarlo tramite il motore di decompressione, senza estrarre su disco. |
| Trattare più voci | L'originale passa a `0x436e10` la configurazione della finestra di compressione, inclusi formato di destinazione e operazioni sul contenuto. | Si possono creare archivi da più file e cartelle e aggiungere o rimuovere elementi da ZIP e 7Z. Il salvataggio sostituisce l'archivio soltanto dopo la scrittura riuscita. |

L'installatore (`0x421ee9`, funzione `0x421399`) e il programma installato (`0x408df0`) includono codice che prepara eventi JSON e li invia all'endpoint di statistiche. Versione e architettura del sistema, orario, identificativo della richiesta e passaggi tra schermate sono tra i campi osservati. `0x41abf0` carica la libreria di crash report e `0x49c8f0` contiene il percorso di verifica cloud. ProZipHL non include queste funzioni, aggiornamenti remoti o servizi in background. I recenti restano in memoria durante l'uso.

Il rifacimento è un gestore desktop. Le funzioni accessorie dell'originale comprendono integrazione con Esplora file, archivi Windows autoestraenti (`0x4833a0`), volumi separati e profili salvati (`0x4af490`). La nuova app ha una propria interfaccia e salva archivi singoli.
