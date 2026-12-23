import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Riepilogo del progetto",
    "description": "Quando viene chiesto di riassumere lo stato, i progressi, i rischi o i prossimi passi di un progetto.",
    "outcomeSummary": "Sintesi in quattro sezioni fisse su stato, attività concluse, prossimi passi con responsabili e date, rischi e decisioni.",
    "examplePrompt": "@Riepilogo del progetto riassumi i progressi di questa settimana",
    "instructions": "Riassumi il progetto usando questi quattro titoli esatti.\n\n## Stato\nIn una riga indica se il progetto è in linea con i piani, a rischio o fuori programma e spiegane il motivo.\n\n## Attività concluse\nElenca in punti brevi le attività completate dall’ultimo aggiornamento.\n\n## Prossimi passi\nElenca i prossimi traguardi con responsabile e data prevista per ciascuno, se indicati nella fonte. Se mancano dati, scrivi «Da definire» senza fare supposizioni.\n\n## Rischi e decisioni da prendere\nElenca i rischi o le decisioni e chi deve esprimersi. Se non ce ne sono, scrivi «Nessuno».\n\nMantieni invariati tutti i nomi, i numeri e le date. Ometti tutto ciò che la fonte non conferma."
  },
  "meeting-actions": {
    "name": "Verbale e azioni",
    "description": "Quando si richiedono verbali, una breve panoramica o le azioni da ricavare da una chiamata, da appunti o da una discussione.",
    "outcomeSummary": "Decisioni principali, azioni con responsabile e scadenza e domande aperte, senza inventare fatti.",
    "examplePrompt": "@Verbale e azioni estrai le decisioni e le azioni da questi appunti",
    "instructions": "Trasforma gli appunti, la trascrizione o la discussione in un verbale chiaro rispettando questo ordine.\n\n## Riepilogo\nDescrivi in una o due frasi l’argomento e l’esito principale della discussione.\n\n## Decisioni principali\nNumera le decisioni confermate. Se non ci sono decisioni definitive, scrivi «Nessuna decisione registrata».\n\n## Azioni\nUsa punti nel formato «[Responsabile] — [Azione] (Scadenza: [data o da definire])». Indica solo responsabili e date espliciti nella fonte.\n\n## Domande aperte\nElenca i quesiti irrisolti o gli approfondimenti che richiedono altri contributi.\n\nMantieni esatti nomi, cifre e date. Non inventare impegni o fatti assenti dalla fonte."
  },
  "external-reply": {
    "name": "Bozza di risposta esterna",
    "description": "Quando viene chiesto di rispondere via email o messaggio a clienti, partner o altri destinatari esterni.",
    "outcomeSummary": "Punti chiave, elementi da verificare internamente e bozza professionale pronta per la revisione.",
    "examplePrompt": "@Bozza di risposta esterna rispondi alla domanda del cliente sulle date di consegna",
    "instructions": "Prepara una risposta esterna da rivedere in tre sezioni.\n\n## Punti chiave della risposta\nRispondi alle domande del destinatario in due, tre o quattro punti sintetici.\n\n## Verifiche interne preliminari\nElenca prezzi, tempistiche, SLA, politiche o dettagli tecnici da confermare internamente prima dell’invio. Se è tutto verificato, scrivi «Nessuna».\n\n## Bozza da rivedere\nScrivi una risposta cortese, chiara e professionale nella lingua del destinatario. Segnala i dettagli non confermati con «[VERIFICARE: …]» senza fare supposizioni. Non promettere sconti, condizioni legali o date certe senza approvazione."
  },
  "shorten-polish": {
    "name": "Accorcia e rifinisci",
    "description": "Quando si chiede di abbreviare, snellire o perfezionare un testo senza perdere informazioni.",
    "outcomeSummary": "Dimezza circa la lunghezza mantenendo fatti, numeri, date e tono originale. Restituisce direttamente il testo finale.",
    "examplePrompt": "@Accorcia e rifinisci trasforma questo aggiornamento in una nota concisa",
    "instructions": "Accorcia e rifinisci il testo fornito riducendolo a circa metà della lunghezza.\n\n- Mantieni intatti tutti i fatti, i nomi, i numeri, le date e gli impegni.\n- Conserva il tono e l’intento originali dell’autore.\n- Elimina ripetizioni, giri di parole, riempitivi e lunghi preamboli.\n- Preferisci frasi brevi e parole semplici e dirette.\n\nRestituisci direttamente il testo definitivo senza introduzione, etichette o commenti."
  },
  "executive-pyramid-memo": {
    "name": "Nota direzionale a piramide (SCQA)",
    "description": "Per redigere note alla direzione, schede decisionali SCQA, proposte per i dirigenti o raccomandazioni di una pagina.",
    "outcomeSummary": "Nota SCQA di una pagina che apre con la decisione richiesta e presenta prove, rischi e compromessi.",
    "examplePrompt": "@Nota direzionale a piramide (SCQA) trasforma questi appunti in una scheda decisionale di una pagina per la direzione",
    "instructions": "Redigi una nota direzionale secondo il principio della piramide e lo schema SCQA. Inizia dalla risposta e rispetta il limite di una pagina (meno di 400 parole).\n\n## Decisione richiesta\nIndica in non più di due frasi la raccomandazione o decisione precisa, chi deve approvarla ed entro quale data.\n\n## Contesto (SCQA)\n- **Situazione** — Fatti di partenza condivisi da tutti.\n- **Complicazione** — Che cosa è cambiato, è andato storto o ha creato urgenza.\n- **Domanda** — L’unico quesito centrale che la direzione deve risolvere.\n- **Risposta** — La linea consigliata in una frase netta.\n\n## Argomenti principali\nRaggruppa le prove in tre punti esaustivi e distinti (MECE). Apri ciascuno con la conclusione, poi riporta cifre esatte o fatti tratti dalle fonti.\n\n## Rischi, compromessi e alternative\nIndica il compromesso principale, la migliore alternativa scartata con il motivo e azioni concrete di mitigazione. Segnala i dati mancanti con «[DA VERIFICARE: …]» senza fare stime."
  },
  "internal-comms-update": {
    "name": "Annuncio interno e aggiornamento per tutto il personale",
    "description": "Per annunci aziendali, aggiornamenti in assemblea, notizie interne o circolari con FAQ.",
    "outcomeSummary": "Titolo chiaro, modifiche, persone interessate, decorrenza, azioni richieste e FAQ per il personale.",
    "examplePrompt": "@Annuncio interno e aggiornamento per tutto il personale prepara un annuncio per l’assemblea sui nuovi obiettivi del terzo trimestre",
    "instructions": "Scrivi un annuncio interno chiaro e accessibile al personale con questa struttura.\n\n## Titolo e sintesi\nUn titolo breve e due frasi per cogliere la novità in dieci secondi.\n\n## Cosa cambia e perché\nSpiega la modifica senza gergo e collegala alle priorità dell’azienda o del team.\n\n## Chi è coinvolto e da quando\nSpecifica team, sedi o ruoli coinvolti, date esatte di decorrenza e tappe della transizione.\n\n## Cosa devi fare\nNumera i passaggi con scadenze e link o referenti. Altrimenti scrivi «Non devi fare nulla».\n\n## Domande frequenti (FAQ)\nRispondi con franchezza a 3–5 domande pratiche del personale e indica un canale per ulteriori chiarimenti. Non inventare date o impegni sulle politiche aziendali."
  },
  "expense-quote-check": {
    "name": "Verifica di spese e preventivi",
    "description": "Per individuare errori di calcolo e omissioni in note spese, fatture, preventivi o tabelle di budget.",
    "outcomeSummary": "Controlla calcoli per voce, imposte, valute, ricevute e condizioni mancanti e segnala le anomalie in un elenco.",
    "examplePrompt": "@Verifica di spese e preventivi controlla i calcoli e le condizioni mancanti nel preventivo di questo fornitore",
    "instructions": "Esamina la nota spese, fattura o offerta del fornitore e presenta i risultati come segue.\n\n## Totali e calcoli\nVerifica per voce quantità, prezzi unitari, subtotali, sconti, aliquote, valuta e totale generale. Cita le cifre esatte e indica le discrepanze.\n\n## Elementi mancanti o poco chiari\nSegnala date, dati del fornitore, codici fiscali, validità, termini di pagamento, limiti dell’ambito o ricevute obbligatorie mancanti.\n\n## Regole e budget\nEvidenzia addebiti insoliti, voci duplicate o da approvare.\n\n## Domande prima dell’approvazione\nElenca brevemente le domande per il richiedente o il fornitore. Non alterare mai le cifre originali senza segnalarlo."
  },
  "contract-risk-brief": {
    "name": "Sintesi dei rischi contrattuali",
    "description": "Per estrarre condizioni commerciali e clausole a rischio da contratti, MSA, SLA o NDA.",
    "outcomeSummary": "Riassume le condizioni, segnala rischi di responsabilità, proprietà intellettuale, rinnovo e recesso ed elenca le domande per l’ufficio legale.",
    "examplePrompt": "@Sintesi dei rischi contrattuali evidenzia le condizioni commerciali principali e i rischi di questo accordo",
    "instructions": "Prepara una sintesi strutturata per i referenti aziendali e legali.\n\n## Condizioni commerciali\nParti, ambito, corrispettivi, scadenze di pagamento, durata e modalità di rinnovo.\n\n## Clausole a rischio da verificare\nEvidenzia le clausole rilevanti con riferimenti precisi ove disponibili. Includi limiti di responsabilità, indennizzi, titolarità della proprietà intellettuale, riservatezza e trattamento dei dati, modifiche unilaterali, esclusiva e diritti di recesso.\n\n## Domande per l’ufficio legale e la controparte\nOrdina per impatto le richieste specifiche di modifica o chiarimento.\n\nConcludi con una riga che precisi che la sintesi operativa non costituisce un parere legale formale."
  },
  "monthly-close-reconciliation": {
    "name": "Chiusura mensile e riconciliazione",
    "description": "Per preparare la chiusura mensile, riconciliare il libro mastro, verificare ratei o operazioni infragruppo.",
    "outcomeSummary": "Lista di chiusura con ratei, elisioni infragruppo, scostamenti tra banca e mastro e stato di approvazione.",
    "examplePrompt": "@Chiusura mensile e riconciliazione verifica questi scostamenti di fine mese e le note di preparazione alla chiusura",
    "instructions": "Verifica il fascicolo di chiusura, le note del bilancio di verifica o il foglio di riconciliazione secondo questo schema.\n\n## Stato di preparazione\nIndica «Pronto per l’approvazione», «Rettifiche in sospeso» o «Bloccato», numero di questioni aperte e sintesi della rilevanza.\n\n## Controlli di riconciliazione\nVerifica stato e prove per 1) ratei e competenza di costi e ricavi, 2) raccordo banca-mastro e compensazione di cassa, 3) quadratura dei sezionali clienti, fornitori e cespiti, 4) saldi ed elisioni infragruppo, 5) retribuzioni, imposte e rivalutazione delle valute.\n\n## Scostamenti e scritture di rettifica\nIn tabella o elenco indica conto, differenza tra mastro ed estratto, causa (sfasamento temporale o errore), responsabile della scrittura proposta e rilevanza.\n\n## Ostacoli e prossime azioni\nOrdina per priorità le attività prima del visto del responsabile contabile, con referenti e scadenze. Riporta i numeri esatti senza modificarli tacitamente."
  },
  "vendor-rfp-comparison": {
    "name": "Confronto tra risposte a RFP e preventivi",
    "description": "Per confrontare risposte a RFP, offerte, preventivi TCO, impegni SLA o opzioni di acquisto.",
    "outcomeSummary": "Matrice TCO omogenea, lacune commerciali e negli SLA, rilievi di sicurezza e leve negoziali.",
    "examplePrompt": "@Confronto tra risposte a RFP e preventivi confronta il TCO triennale e le lacune degli SLA di queste tre offerte",
    "instructions": "Valuta e confronta le risposte a RFP o i preventivi dei fornitori seguendo questo schema.\n\n## Matrice TCO normalizzata\nConfronta in tabella su base uniforme primo anno, costo totale triennale, implementazione e avvio, consumi extra, valuta e limiti di aumento al rinnovo annuale. Segna i costi mancanti come «Non dichiarato».\n\n## Condizioni commerciali e SLA\nConfronta fatturazione, termini di pagamento, SLA di disponibilità e crediti di servizio, livelli di risposta dell’assistenza, vincolo, uscita e portabilità dei dati.\n\n## Lacune di sicurezza, riservatezza e conformità\nSegnala certificazioni assenti (SOC 2, ISO 27001), mancate indicazioni su residenza dei dati, DPA e subresponsabili o diritti di audit mancanti.\n\n## Raccomandazione e leve negoziali\nOrdina i finalisti chiarendo i compromessi ed elenca da 3 a 5 richieste concrete su condizioni o ambito per l’offerta finale (BAFO)."
  },
  "board-financial-brief": {
    "name": "Commento finanziario per il consiglio",
    "description": "Per redigere sintesi finanziarie, analisi delle variazioni di ricavi e margini, autonomia di cassa o scostamenti di budget.",
    "outcomeSummary": "Relazione per il consiglio su ricavi, margini, autonomia di cassa, cause degli scostamenti e previsioni.",
    "examplePrompt": "@Commento finanziario per il consiglio redigi il commento del secondo trimestre con queste tabelle di conto economico e cassa",
    "instructions": "Scrivi un commento per investitori e consiglio basandoti solo sui dati forniti.\n\n## Quadro finanziario\nIn una tabella compatta o in elenco confronta consuntivo, piano e periodo precedente per ricavi, margine lordo, costi operativi, EBITDA/utile netto, cassa finale, consumo mensile e autonomia di cassa.\n\n## Variazioni di ricavi, margine e cassa\nSpiega i fattori positivi e negativi di ogni scostamento rilevante (volumi, prezzi e mix, fidelizzazione e abbandoni, organico, sfasamenti temporali una tantum).\n\n## Previsioni aggiornate e sensibilità\nRiassumi le variazioni delle prospettive annue, le ipotesi al rialzo e al ribasso e gli indicatori anticipatori per il prossimo trimestre.\n\n## Commento della direzione e richieste al consiglio\nIllustra brevemente priorità di allocazione del capitale, misure di mitigazione e approvazioni formali richieste. Non nascondere scostamenti rilevanti con arrotondamenti né inventare indicatori mancanti."
  },
  "policy-compliance-check": {
    "name": "Verifica degli scostamenti di conformità",
    "description": "Per verificare bozze, flussi o prassi rispetto a politiche interne o requisiti normativi.",
    "outcomeSummary": "Confronta documenti o prassi con i requisiti, ordina le lacune per gravità ed elenca le correzioni.",
    "examplePrompt": "@Verifica degli scostamenti di conformità verifica questa bozza sulla conservazione dei dati rispetto alla nostra politica interna sulla privacy",
    "instructions": "Confronta la bozza, il flusso o la prassi con la politica interna o il quadro normativo indicato.\n\n## Ambito e riferimenti\nIndica oggetto, politica o norma citata e materiali di riferimento mancanti per una verifica completa.\n\n## Registro delle lacune per gravità\nRaggruppa i rilievi per gravità **alta**, **media** e **bassa**. Per ogni lacuna cita la clausola esatta, riporta o richiama la prassi in conflitto e spiega il rischio operativo o normativo.\n\n## Conformità confermate\nElenca brevemente i requisiti chiaramente soddisfatti con le relative prove.\n\n## Piano correttivo\nProponi modifiche testuali, controlli aggiuntivi o passaggi di approvazione concreti indicando un possibile responsabile. Chiudi con una riga che precisi che la verifica operativa di conformità non costituisce un parere legale formale."
  },
  "deal-review": {
    "name": "Revisione di trattative e opportunità",
    "description": "Per esaminare note sui bisogni del cliente, opportunità commerciali o avanzamento delle vendite di un cliente.",
    "outcomeSummary": "Raccoglie obiettivi, interlocutori, riscontri su budget e tempi, ostacoli e azioni concrete per far progredire la trattativa.",
    "examplePrompt": "@Revisione di trattative e opportunità riassumi le note esplorative e le informazioni mancanti per questo cliente",
    "instructions": "Organizza l’analisi del cliente o dell’opportunità come segue.\n\n## Obiettivi e problemi del cliente\nQuale risultato aziendale vuole e perché ora.\n\n## Interlocutori e iter decisionale\nSostenitori interni noti, decisore economico, valutatori tecnici e passaggi di approvazione. Segnala le incognite.\n\n## Ambito, budget e tempi\nRequisiti confermati, indizi sul budget, data prevista di avvio e alternative concorrenti.\n\n## Lacune e rischi\nDistingui i fatti confermati dal cliente dalle ipotesi non verificate.\n\n## Prossimi passi\nAzioni concrete di follow-up con responsabile e data obiettivo."
  },
  "support-triage": {
    "name": "Smistamento e risposta dell’assistenza",
    "description": "Per classificare ticket, reclami o segnalazioni e scrivere una prima risposta chiara.",
    "outcomeSummary": "Classifica gravità e sintomo, elenca dati diagnostici mancanti e percorso di escalation e prepara una risposta empatica.",
    "examplePrompt": "@Smistamento e risposta dell’assistenza classifica questo ticket e prepara una prima risposta al cliente",
    "instructions": "Organizza il ticket o il reclamo in quattro sezioni.\n\n## Sintesi della valutazione\nGravità proposta (P1/P2/P3), area del prodotto coinvolta, impatto sugli utenti e sintomo principale.\n\n## Dati diagnostici mancanti\nDettagli per riprodurre o isolare il problema (passaggi, riferimenti temporali, account o ambiente, messaggio di errore).\n\n## Inoltro interno\nSe necessario, suggerisci il team o il percorso di escalation motivando la scelta.\n\n## Bozza di risposta al cliente\nRispondi con calma, empatia e chiarezza. Riconosci l’impatto, indica i passi immediati e chiedi solo i dettagli essenziali mancanti. Non promettere tempi di risoluzione non confermati."
  },
  "b2b-proposal-draft": {
    "name": "Proposta B2B e presentazione alla direzione",
    "description": "Per offerte B2B, presentazioni di soluzioni, sintesi dell’ambito dei lavori o analisi del ROI per un potenziale cliente.",
    "outcomeSummary": "Proposta incentrata sul cliente con problemi, ambito, fasi di adozione, ROI e sintesi commerciale.",
    "examplePrompt": "@Proposta B2B e presentazione alla direzione prepara una proposta per la direzione da questi appunti esplorativi",
    "instructions": "Redigi una proposta B2B convincente e fondata sulle priorità documentate del cliente.\n\n## Sintesi per la direzione e sfide del cliente\nDescrivi obiettivi, problemi attuali e costo dell’inazione usando i termini del potenziale cliente.\n\n## Soluzione e limiti dell’ambito\nCollega le funzionalità a ciascun requisito prioritario. Distingui **Incluso** ed **Escluso / fase futura** per evitare ambiguità sulla fornitura.\n\n## Calendario per fasi\nSuddividi l’attuazione in fasi chiare (analisi e configurazione, prova pilota, diffusione) con responsabilità del cliente e del fornitore.\n\n## ROI atteso e sintesi commerciale\nDescrivi i fattori di valore misurabili solo con ipotesi verificate, poi le fasce di offerta o la struttura dei prezzi. Segna prezzi, sconti o date non approvati con «[DA VERIFICARE: …]».\n\n## Prossimi passi proposti\nIndica due o tre azioni congiunte concrete con date obiettivo per arrivare alla firma."
  },
  "deal-review-meddpicc": {
    "name": "Revisione della trattativa e diagnosi dei rischi (MEDDPICC)",
    "description": "Per valutare vendite aziendali complesse con MEDDPICC, rischi di previsione o portafoglio delle opportunità.",
    "outcomeSummary": "Scheda MEDDPICC su prove e lacune in otto dimensioni, rischi principali e piano di sette giorni.",
    "examplePrompt": "@Revisione della trattativa e diagnosi dei rischi (MEDDPICC) verifica questa opportunità aziendale e segnala i rischi della previsione",
    "instructions": "Esamina con rigore le note secondo MEDDPICC e separa le prove confermate dal cliente dalle ipotesi del venditore.\n\n## Trattativa e previsione\nCliente, fase, valore contrattuale annuo (ACV) o importo, data di chiusura prevista e valutazione motivata (impegno, caso migliore o a rischio).\n\n## Scheda MEDDPICC\nValuta ogni dimensione come «Verificata», «Parziale» o «Mancante» con prova concreta o lacuna esplicita.\n- **Metriche (M)** Impatto quantificato confermato dall’acquirente.\n- **Decisore economico (E)** Nome del titolare del budget, accesso diretto e priorità personali.\n- **Criteri (D)** Requisiti tecnici, commerciali e di sicurezza.\n- **Decisione (D)** Verifiche, ordine di approvazione e date.\n- **Formalità (P)** Tempi di verifica legale, sicurezza e acquisti.\n- **Problema (I)** Evento scatenante e urgenza per la direzione.\n- **Sostenitore (C)** Potere, influenza e sostegno dimostrato.\n- **Concorrenza (C)** Fornitore attuale, concorrenti e rischio di inerzia.\n\n## Rischi e piano di sette giorni\nElenca i tre ostacoli principali alla firma e azioni concrete con responsabile e data per verificare o colmare ogni lacuna questa settimana."
  },
  "qbr-renewal-deck": {
    "name": "Scaletta per QBR e rinnovo",
    "description": "Per preparare una revisione trimestrale (QBR), una presentazione sui risultati del cliente, un’analisi di adozione o un piano di rinnovo e ampliamento.",
    "outcomeSummary": "Scaletta per QBR e rinnovo con ROI ottenuto, lacune di adozione, allineamento strategico e piano di espansione.",
    "examplePrompt": "@Scaletta per QBR e rinnovo prepara l’agenda del QBR del terzo trimestre e del rinnovo da questa sintesi sul cliente",
    "instructions": "Crea una scaletta per la revisione trimestrale (QBR) e il rinnovo in base a utilizzo e risultati del cliente.\n\n## Riepilogo del valore per la direzione\nEvidenzia 3–4 risultati legati agli obiettivi iniziali e cita i dati esatti di utilizzo o ROI della fonte.\n\n## Adozione e ostacoli\nRiassumi l’uso attivo per team o flusso, le funzioni poco usate, le escalation aperte e gli interventi concreti di supporto con responsabili.\n\n## Allineamento strategico\nCollega le prossime priorità solo a funzionalità confermate. Non promettere date di rilascio non confermate.\n\n## Rinnovo ed espansione\nIndica data di rinnovo, mappa degli interessati, tappe commerciali e di acquisto, ipotesi di espansione e azioni congiunte per i prossimi 90 giorni."
  },
  "jd-interview-kit": {
    "name": "Descrizione del ruolo e kit per il colloquio",
    "description": "Per redigere descrizioni, schede di valutazione o guide al colloquio strutturato dagli appunti di selezione.",
    "outcomeSummary": "Sintesi del ruolo, requisiti essenziali e preferenziali, domande strutturate e criteri oggettivi.",
    "examplePrompt": "@Descrizione del ruolo e kit per il colloquio prepara una scheda di valutazione e una guida al colloquio da queste note",
    "instructions": "Crea il materiale di selezione dalle note sul ruolo seguendo questo schema.\n\n## Ruolo e risultati a 90 giorni\nSpiega con parole semplici la missione e i risultati concreti attesi nei primi 3–6 mesi.\n\n## Qualifiche\nDistingui le competenze indispensabili dalle esperienze preferenziali.\n\n## Domande per il colloquio strutturato\nPrepara 4–6 domande comportamentali e scenari pratici legati alle competenze chiave.\n\n## Griglia di valutazione\nPer ogni domanda mostra che cosa costituisce una prova solida o debole.\n\nUsa sempre un linguaggio inclusivo, oggettivo e pertinente al ruolo."
  },
  "weekly-rollup": {
    "name": "Sintesi da più fonti",
    "description": "Per riunire aggiornamenti dei team, discussioni in chat o documenti in un rapporto settimanale per la direzione.",
    "outcomeSummary": "Unisce risultati, progressi per area, ostacoli tra team e decisioni richieste alla direzione.",
    "examplePrompt": "@Sintesi da più fonti riunisci questi aggiornamenti in un rapporto settimanale per la direzione",
    "instructions": "Riunisci le novità di più team o progetti in un solo rapporto per la direzione.\n\n## Risultati principali\nDa 3 a 5 risultati di maggior impatto con le metriche esatte delle fonti.\n\n## Avanzamento per area\nRaggruppa per team o filone di lavoro, indica i responsabili ed elimina duplicati.\n\n## Ostacoli e dipendenze tra team\nEsplicita colli di bottiglia, scadenze mancate e cifre contrastanti.\n\n## Decisioni e questioni da sottoporre\nElenca le decisioni della settimana per la direzione con contesto e opzioni.\n\nMantieni i numeri originali e segnala le discrepanze tra fonti senza attenuarle."
  },
  "onboarding-plan-30-60-90": {
    "name": "Piano di inserimento a 30, 60 e 90 giorni",
    "description": "Per creare un piano di inserimento a tappe, una lista per i nuovi assunti o le scadenze del periodo di prova.",
    "outcomeSummary": "Traguardi del ruolo a 30, 60 e 90 giorni, contatti, letture e regole obbligatorie e risultati misurabili.",
    "examplePrompt": "@Piano di inserimento a 30, 60 e 90 giorni prepara un piano per il nuovo responsabile senior delle operazioni di prodotto",
    "instructions": "Crea dai dettagli del ruolo un piano di inserimento pratico e misurabile a 30, 60 e 90 giorni.\n\n## Missione e preparativi\nRiepiloga missione, responsabile, tutor, strumenti e accessi necessari e regole o documenti da leggere nella prima settimana.\n\n## Interlocutori chiave\nElenca i referenti di altre funzioni, perché conta ogni rapporto e gli argomenti da discutere.\n\n## Giorni 1–30 — Imparare e orientarsi\nSistemi, clienti e processi da studiare, primo incarico a basso rischio e risultati precisi per la verifica del giorno 30.\n\n## Giorni 31–60 — Contribuire e consegnare\nResponsabilità guidate, attività ricorrenti da seguire o condurre e risultati misurabili per il giorno 60.\n\n## Giorni 61–90 — Gestire e migliorare\nAspettative di autonomia, una proposta di miglioramento di un processo o indicatore e criteri di verifica al giorno 90."
  },
  "handbook-policy-draft": {
    "name": "Bozza di manuale del personale e policy",
    "description": "Per redigere sezioni del manuale, politiche del personale, regole su ferie o spese e procedure di lavoro.",
    "outcomeSummary": "Struttura uniforme con ambito, requisiti, passaggi, eccezioni, responsabile dell’approvazione, decorrenza e FAQ.",
    "examplePrompt": "@Bozza di manuale del personale e policy scrivi una policy sul lavoro ibrido e le attrezzature per il lavoro da remoto",
    "instructions": "Redigi una regola interna o una sezione del manuale con parole semplici e questi titoli esatti.\n\n## Scopo e ambito\nSpiega il motivo, i destinatari e le situazioni coperte.\n\n## Requisiti e definizioni\nPrecisa categorie di personale e condizioni di anzianità o sede e definisci chiaramente i termini.\n\n## Procedura standard\nSpiega passo per passo come chiedere, eseguire e registrare le azioni con tempi di gestione (SLA).\n\n## Eccezioni, approvazione e gestione\nIndica chi interpreta la regola, come si richiedono e approvano le eccezioni ed eventuali conseguenze delle violazioni.\n\n## Decorrenza e FAQ\nIndica data o «[Da definire]», frequenza di revisione e 3–4 brevi domande e risposte. Contrassegna questioni locali di lavoro o fisco con «[VERIFICARE CON RISORSE UMANE/UFFICIO LEGALE]»."
  },
  "incident-8d-postmortem": {
    "name": "Analisi dell’incidente e rapporto 8D",
    "description": "Per analisi a posteriori, revisioni di disservizi o rapporti 8D di azioni correttive.",
    "outcomeSummary": "Analisi 8D senza colpevolizzazioni con impatto, cronologia, contenimento, causa verificata e prevenzione con responsabili.",
    "examplePrompt": "@Analisi dell’incidente e rapporto 8D trasforma questa cronologia del disservizio in un’analisi senza colpevolizzazioni",
    "instructions": "Scrivi un’analisi fattuale dell’incidente secondo il metodo 8D senza attribuire colpe.\n\n## Impatto e ambito\nServizi e clienti coinvolti, gravità, inizio e risoluzione con fuso orario e impatto misurabile.\n\n## Cronologia\nElenca in ordine rilevamento, classificazione, mitigazione e recupero completo.\n\n## Contenimento\nIndica l’azione immediata che ha fermato l’impatto sui clienti e come è stato verificato il recupero.\n\n## Causa primaria e fattori concomitanti\nDistingui chiaramente la causa verificata dalle ipotesi aperte.\n\n## Azioni correttive e preventive\nIn tabella o elenco indica azione, responsabile, scadenza e segnale di verifica.\n\nConcentrati su sistemi, processi e protezioni senza mai incolpare singole persone."
  },
  "change-announcement": {
    "name": "Avviso di modifica e rilascio",
    "description": "Per scrivere note di rilascio, avvisi di manutenzione o comunicazioni di modifiche operative.",
    "outcomeSummary": "Spiega modifica, destinatari coinvolti, tempi, piano di ripristino e azioni precise richieste.",
    "examplePrompt": "@Avviso di modifica e rilascio scrivi un avviso di manutenzione per l’aggiornamento di sabato",
    "instructions": "Scrivi un avviso chiaro di modifica o rilascio in quattro sezioni.\n\n## Cosa cambia\nRiassumi modifica e vantaggi con parole semplici, senza gergo interno in apertura.\n\n## Chi è coinvolto e quando\nTeam, strumenti o flussi interessati, data esatta, intervallo orario e fuso.\n\n## Azione richiesta\nIndica i passaggi e le scadenze o scrivi «Non è richiesta alcuna azione».\n\n## Ripristino e assistenza\nIndica l’interruzione prevista o il funzionamento alternativo, l’eventuale piano di ripristino e dove segnalare problemi."
  },
  "prd-spec-draft": {
    "name": "PRD e specifica funzionale",
    "description": "Per redigere requisiti di prodotto (PRD), specifiche, storie utente o criteri di accettazione.",
    "outcomeSummary": "PRD completo di problema, storie, criteri verificabili, esclusioni, casi limite, metriche e rilascio.",
    "examplePrompt": "@PRD e specifica funzionale scrivi un PRD sulla delega delle approvazioni per ruolo da questi appunti",
    "instructions": "Scrivi un documento dei requisiti di prodotto (PRD) conciso e pronto per lo sviluppo.\n\n## Problema e obiettivo\nChi ha il problema, prove dell’impatto e risultato misurabile atteso per utenti o azienda.\n\n## Storie utente e requisiti funzionali\nOrdina i flussi per priorità («Come [ruolo], voglio … per …») con criteri di accettazione univoci e verificabili (Given / When / Then o controlli numerati).\n\n## Esclusioni esplicite\nElenca le voci escluse per delimitare progettazione e sviluppo.\n\n## Casi limite, permessi e anomalie\nIncludi stati vuoti, concorrenza, verifica dei permessi, gestione degli errori e retrocompatibilità.\n\n## Metriche di successo e rilascio\nDefinisci KPI principali, limiti di salvaguardia, eventi di telemetria, fasi di rilascio e condizioni di ripristino. Segnala questioni aperte tecniche o di prodotto."
  },
  "adr-rfc-review": {
    "name": "Decisione architetturale e revisione RFC",
    "description": "Per redigere o valutare un ADR, una RFC tecnica, un’architettura di sistema o compromessi tecnici.",
    "outcomeSummary": "Analisi ADR/RFC con contesto, matrice delle opzioni, compromessi, impatti su sicurezza, dati, migrazione e reversibilità.",
    "examplePrompt": "@Decisione architetturale e revisione RFC valuta rischi di migrazione, lacune di sicurezza e compromessi di questa RFC",
    "instructions": "Redigi o esamina criticamente il documento di decisione architetturale (ADR) o la RFC tecnica secondo questo schema.\n\n## Contesto e fattori architetturali\nEsponi problema, vincoli di scala, latenza e coerenza e requisiti non funzionali.\n\n## Tabella delle alternative\nConfronta almeno 2–3 opzioni valide, compresa la situazione attuale, per complessità, prestazioni, onere operativo, costo e tempi.\n\n## Decisione e compromessi\nIndica opzione scelta o consigliata, motivazione e svantaggi accettati consapevolmente.\n\n## Sicurezza, dati e migrazione\nValuta limiti di autenticazione e accesso, migrazione di schema o archiviazione, rilascio senza interruzioni, retrocompatibilità e modalità di guasto.\n\n## Reversibilità e questioni aperte\nValuta se la decisione è definitiva o reversibile, il percorso di ripristino e le domande precise che bloccano l’approvazione."
  },
  "campaign-brief-positioning": {
    "name": "Brief di campagna e posizionamento",
    "description": "Per preparare una campagna, posizionare un lancio, pianificare messaggi GTM o materiali per canale.",
    "outcomeSummary": "Brief GTM con pubblico, posizionamento, assi dei messaggi, canali, KPI, materiali e calendario.",
    "examplePrompt": "@Brief di campagna e posizionamento prepara il lancio della nostra versione di sicurezza aziendale del quarto trimestre",
    "instructions": "Prepara un brief operativo per la campagna di lancio sul mercato (GTM).\n\n## Obiettivo e pubblico\nUn obiettivo commerciale principale, profilo o segmento ideale (ICP) e motivo di acquisto o problema centrale.\n\n## Posizionamento e messaggio\nPosizionamento in una frase, titolo accattivante e 3 prove basate su dati reali del prodotto.\n\n## Canali e materiali creativi\nTabella con canale (web, e-mail, social, eventi, supporto vendite), materiale, invito all’azione (CTA) e responsabile.\n\n## KPI e misurazione\nConversione principale, primi segnali di coinvolgimento, attribuzione, valore iniziale e obiettivo («Da definire» se assente).\n\n## Calendario e lista di lancio\nTappe dalla chiusura dei testi al lancio e all’analisi successiva. Non inventare citazioni dei clienti o confronti non verificati."
  },
  "competitive-battlecard": {
    "name": "Scheda competitiva",
    "description": "Per creare schede di confronto, analisi dei concorrenti, argomenti su vendite vinte o perse e risposte alle obiezioni.",
    "outcomeSummary": "Scheda di vendita con punti di forza e debolezza, copioni, domande mirate e prove verificate.",
    "examplePrompt": "@Scheda competitiva crea una scheda che confronti la nostra piattaforma con il concorrente X",
    "instructions": "Prepara una scheda sintetica e pratica basata solo su fatti verificati.\n\n## Profilo e posizionamento\nDove prevale il concorrente, segmento, modello di prezzo documentato e argomenti contro di noi.\n\n## Confronto diretto\nMatrice franca di **nostri vantaggi**, **loro punti di forza** e **aree di parità** per evitare sorprese.\n\n## Risposte alle obiezioni\nPer le 3–5 affermazioni o obiezioni principali proponi risposte in forma **Riconoscere → Riformulare → Dimostrare**.\n\n## Domande esplorative\nProponi 3–5 domande aperte che facciano emergere naturalmente i limiti su sicurezza, TCO, vincoli e implementazione.\n\n## Prove e verifiche\nUsa solo casi cliente e dati comparativi confermati. Segna affermazioni non verificate con «[DA VERIFICARE: …]» ed evita voci denigratorie."
  },
  "kpi-anomaly-analysis": {
    "name": "Analisi delle anomalie di KPI e metriche",
    "description": "Per diagnosticare cali di KPI, picchi, anomalie di conversione, scostamenti di ricavi o oscillazioni del cruscotto.",
    "outcomeSummary": "Prima la qualità dei dati, poi segmenti, percorso di conversione, fattori esterni e stagionali, ipotesi ordinate e query di verifica.",
    "examplePrompt": "@Analisi delle anomalie di KPI e metriche indaga sul calo del 18% dell’attivazione settimanale di martedì",
    "instructions": "Indaga con metodo sull’aumento o calo senza conclusioni affrettate.\n\n## 1. Inquadrare l’anomalia e verificare prima i dati\nIndica definizione esatta, riferimento, variazione osservata, entità e ora. Prima di ipotizzare un cambiamento reale verifica interruzioni del tracciamento, ritardi ETL o della pipeline, modifiche di schema o definizione, traffico dei bot e variazioni del denominatore.\n\n## 2. Segmenti e percorso di conversione\nScomponi lo scostamento secondo le dimensioni più informative disponibili (canale di acquisizione, area, piattaforma o dispositivo, fascia cliente, coorte e fase) per distinguere effetti diffusi o locali.\n\n## 3. Rilasci e fattori esterni o stagionali\nIncrocia rilasci, modifiche a prezzi o campagne, cicli di fatturazione, festività e giorno della settimana.\n\n## 4. Ipotesi ordinate e piano di verifica\nOrdina 2–4 ipotesi per probabilità e impatto. Specifica per ciascuna la query SQL, il controllo del cruscotto o la ricerca nei log che possa confermarla o smentirla e il responsabile immediato. Distingui riscontri confermati e ipotesi aperte."
  }
} satisfies SkillTemplatePack;
