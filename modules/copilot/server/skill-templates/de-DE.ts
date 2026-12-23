import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Projektübersicht",
    "description": "Bei Fragen zu Stand, Fortschritt, Risiken oder nächsten Schritten eines Projekts.",
    "outcomeSummary": "Kurzbericht mit vier festen Teilen zu Stand, Erledigtem, nächsten Schritten mit Zuständigkeiten und Terminen sowie Risiken und Entscheidungen.",
    "examplePrompt": "@Projektübersicht fasse die Fortschritte dieser Woche zusammen",
    "instructions": "Fassen Sie das Projekt unter genau diesen vier Überschriften zusammen.\n\n## Stand\nNennen Sie in einer Zeile den Stand (im Plan, gefährdet oder vom Plan abgewichen) und den Grund.\n\n## Erledigt\nListen Sie die seit dem letzten Bericht erledigten Arbeiten in knappen Stichpunkten auf.\n\n## Nächste Schritte\nNennen Sie die anstehenden Meilensteine jeweils mit verantwortlicher Person und Zieltermin aus der Quelle. Schreiben Sie bei fehlenden Angaben „Noch offen“, ohne zu raten.\n\n## Risiken und nötige Entscheidungen\nListen Sie Risiken oder Entscheidungen auf und nennen Sie die Personen, deren Einschätzung gefragt ist. Gibt es keine, schreiben Sie „Keine“.\n\nÜbernehmen Sie alle Namen, Zahlen und Daten unverändert. Lassen Sie alles weg, was die Quelle nicht belegt."
  },
  "meeting-actions": {
    "name": "Besprechungsnotizen und Aufgaben",
    "description": "Für Protokolle, Kurzüberblicke oder Aufgaben aus einem Anruf, Notizen oder einem Diskussionsverlauf.",
    "outcomeSummary": "Wichtige Beschlüsse, Aufgaben mit Zuständigkeit und Frist sowie offene Fragen ohne erfundene Angaben.",
    "examplePrompt": "@Besprechungsnotizen und Aufgaben extrahiere Beschlüsse und Aufgaben aus diesen Notizen",
    "instructions": "Erstellen Sie aus Notizen, Transkript oder Diskussionsverlauf ein übersichtliches Protokoll in dieser Reihenfolge.\n\n## Zusammenfassung\nNennen Sie in ein bis zwei Sätzen das Thema und das wichtigste Ergebnis.\n\n## Wichtige Beschlüsse\nNummerieren Sie die bestätigten Beschlüsse. Gibt es keine endgültige Entscheidung, schreiben Sie „Keine Beschlüsse vermerkt“.\n\n## Aufgaben\nNutzen Sie Stichpunkte im Format „[Zuständige Person] — [Aufgabe] (Fällig: [Datum oder offen])“. Geben Sie nur ausdrücklich genannte Personen und Termine an.\n\n## Offene Fragen\nNennen Sie ungeklärte Fragen oder Folgepunkte, zu denen noch Rückmeldungen fehlen.\n\nÜbernehmen Sie Namen, Zahlen und Daten exakt. Erfinden Sie keine Zusagen oder Tatsachen, die in der Quelle fehlen."
  },
  "external-reply": {
    "name": "Externe Antwort entwerfen",
    "description": "Für Antwortentwürfe per E-Mail oder Nachricht an Kunden, Partner oder andere externe Kontakte.",
    "outcomeSummary": "Antwortpunkte, intern zu klärende Fragen und ein professioneller Antwortentwurf zur Prüfung.",
    "examplePrompt": "@Externe Antwort entwerfen beantworte diese Kundenfrage zu den Lieferterminen",
    "instructions": "Bereiten Sie eine externe Antwort zur Prüfung unter drei Überschriften vor.\n\n## Wichtigste Antwortpunkte\nGehen Sie in zwei bis vier kurzen Stichpunkten auf die Fragen des Empfängers ein.\n\n## Vorab intern prüfen\nListen Sie Preise, Termine, SLA, Richtlinien und technische Details auf, die vor dem Versand intern zu bestätigen sind. Ist alles geprüft, schreiben Sie „Nichts“.\n\n## Antwortentwurf zur Prüfung\nFormulieren Sie in der Sprache des Empfängers höflich, klar und professionell. Kennzeichnen Sie unbestätigte Details mit „[PRÜFEN: …]“, ohne zu raten. Sagen Sie keine ungenehmigten Rabatte, rechtlichen Bedingungen oder festen Termine zu."
  },
  "shorten-polish": {
    "name": "Kürzen und überarbeiten",
    "description": "Wenn ein Text gestrafft, gekürzt oder sprachlich verbessert werden soll, ohne Fakten zu verlieren.",
    "outcomeSummary": "Kürzt den Text etwa um die Hälfte, erhält Fakten, Zahlen, Daten und Ton und liefert direkt die Endfassung.",
    "examplePrompt": "@Kürzen und überarbeiten mache aus diesem Zwischenstand eine knappe Notiz",
    "instructions": "Kürzen und überarbeiten Sie den vorliegenden Text auf etwa die halbe Länge.\n\n- Lassen Sie alle Fakten, Namen, Zahlen, Daten und Zusagen unverändert.\n- Bewahren Sie den ursprünglichen Ton und die Absicht der schreibenden Person.\n- Streichen Sie Wiederholungen, vage Einschränkungen, Füllwörter und lange Vorreden.\n- Bevorzugen Sie kurze Sätze und klare, einfache Wörter.\n\nGeben Sie direkt den fertigen Text ohne Einleitung, Kennzeichnung oder Kommentar aus."
  },
  "executive-pyramid-memo": {
    "name": "Entscheidungsvorlage nach dem Pyramidenprinzip (SCQA)",
    "description": "Für Vorstandsnotizen, SCQA-Entscheidungsvorlagen, Vorschläge an die Geschäftsleitung oder einseitige Empfehlungen.",
    "outcomeSummary": "Einseitige SCQA-Vorlage mit der erbetenen Entscheidung zu Beginn, gefolgt von Belegen, Risiken und Abwägungen.",
    "examplePrompt": "@Entscheidungsvorlage nach dem Pyramidenprinzip (SCQA) erstelle aus diesen Notizen eine einseitige Entscheidungsvorlage für die Geschäftsleitung",
    "instructions": "Verfasse nach dem Pyramidenprinzip und SCQA eine Vorlage für die Geschäftsleitung. Beginne mit der Antwort und bleibe strikt auf einer Seite (unter 400 Wörter).\n\n## Erbetene Entscheidung\nNenne in höchstens zwei Sätzen die genaue Empfehlung oder nötige Entscheidung, wer zustimmen muss und bis wann.\n\n## Hintergrund (SCQA)\n- **Situation** – Unstrittige Fakten zur Ausgangslage.\n- **Komplikation** – Was sich geändert hat, schiefging oder Eile erfordert.\n- **Frage** – Die eine Kernfrage, die die Leitung klären muss.\n- **Antwort** – Die empfohlene Richtung in einem klaren Satz.\n\n## Tragende Argumente\nOrdne alle Belege drei überschneidungsfreien Punkten zu (MECE). Beginne jeweils mit der Kernaussage, gefolgt von exakten Zahlen oder Fakten aus der Quelle.\n\n## Risiken, Abwägungen und Alternativen\nNenne den wichtigsten Zielkonflikt, die beste verworfene Alternative samt Grund und konkrete Gegenmaßnahmen. Markiere fehlende Kennzahlen mit „[PRÜFEN: …]“, ohne sie zu schätzen."
  },
  "internal-comms-update": {
    "name": "Interne Mitteilung und Update für die Belegschaft",
    "description": "Für Firmenmitteilungen, Berichte an die Belegschaft, Neuigkeiten aus der Organisation oder Rundschreiben mit FAQ.",
    "outcomeSummary": "Klare Überschrift, Änderungen, Betroffene, Stichtag, Handlungsbedarf und FAQ für Beschäftigte.",
    "examplePrompt": "@Interne Mitteilung und Update für die Belegschaft verfasse eine Mitteilung für die Belegschaft zu den neuen Zielen im dritten Quartal",
    "instructions": "Verfasse eine klare, gut verständliche interne Mitteilung mit folgendem Aufbau.\n\n## Überschrift und Kurzfassung\nEine knappe Überschrift und zwei Sätze, die die Nachricht in zehn Sekunden vermitteln.\n\n## Was sich ändert und warum\nErkläre die Änderung ohne Fachjargon und stelle den Bezug zu den Prioritäten des Unternehmens oder Teams her.\n\n## Betroffene und Stichtag\nNenne betroffene Teams, Standorte oder Rollen, genaue Starttermine und Meilensteine des Übergangs.\n\n## Was Sie tun müssen\nNummeriere die Schritte mit Fristen und Links oder Zuständigen. Schreibe andernfalls ausdrücklich „Sie müssen nichts unternehmen.“\n\n## Häufige Fragen (FAQ)\nBeantworte drei bis fünf praktische Fragen der Beschäftigten offen und nenne einen Kontaktweg für Rückfragen. Erfinde keine Termine oder Zusagen zu Regelungen."
  },
  "expense-quote-check": {
    "name": "Ausgaben und Angebote prüfen",
    "description": "Für Rechenfehler und Lücken in Spesenabrechnungen, Rechnungen, Lieferantenangeboten oder Budgettabellen.",
    "outcomeSummary": "Prüft Positionsbeträge, Steuern, Währungen, fehlende Belege und Bedingungen und markiert Auffälligkeiten in einer Checkliste.",
    "examplePrompt": "@Ausgaben und Angebote prüfen prüfe dieses Lieferantenangebot auf Rechenfehler und fehlende Bedingungen",
    "instructions": "Prüfe die Spesenabrechnung, Rechnung oder das Angebot und gliedere den Befund wie folgt.\n\n## Summen und Berechnungen\nPrüfe je Position Menge, Einzelpreis, Zwischensumme, Rabatte, Steuersatz, Währung und Gesamtsumme. Zitiere genaue Zahlen und nenne Abweichungen.\n\n## Fehlende oder unklare Angaben\nBenenne fehlende Datumsangaben, Lieferantendaten, Steuernummern, Gültigkeitsfristen, Zahlungsbedingungen, Leistungsgrenzen oder Pflichtbelege.\n\n## Richtlinien und Budget\nHebe ungewöhnliche Kosten, doppelte Positionen und Genehmigungsbedarf hervor.\n\n## Fragen vor der Freigabe\nListe kurz die Rückfragen an Antragsteller oder Lieferanten auf. Ändere Originalzahlen nie stillschweigend."
  },
  "contract-risk-brief": {
    "name": "Überblick über Vertragsrisiken",
    "description": "Um bei Verträgen, MSA, SLA oder NDA wesentliche Geschäftskonditionen und Risikoklauseln zu erfassen.",
    "outcomeSummary": "Fasst Konditionen zusammen, markiert Risiken bei Haftung, Schutzrechten, Verlängerung und Kündigung und sammelt Fragen an die Rechtsabteilung.",
    "examplePrompt": "@Überblick über Vertragsrisiken hebe die wichtigsten Konditionen und Risiken dieser Vereinbarung hervor",
    "instructions": "Erstelle für Fach- und Rechtsabteilung einen strukturierten Prüfbericht.\n\n## Geschäftskonditionen\nParteien, Umfang, Entgelte, Zahlungsplan, Laufzeit und Verlängerungsregeln.\n\n## Zu prüfende Risikoklauseln\nKennzeichne wichtige Klauseln möglichst mit genauen Fundstellen. Prüfe Haftungsgrenzen, Freistellung, Rechte am geistigen Eigentum, Vertraulichkeit und Datenverarbeitung, einseitige Änderungen, Exklusivität und Kündigungsrechte.\n\n## Fragen an Rechtsabteilung und Gegenpartei\nOrdne konkrete Änderungs- oder Klärungsfragen nach Auswirkung.\n\nSchließe mit einer Zeile ab, dass dies eine betriebliche Prüfübersicht ist und keine formelle Rechtsberatung darstellt."
  },
  "monthly-close-reconciliation": {
    "name": "Monatsabschluss und Kontenabstimmung",
    "description": "Für Abschlusschecklisten, Hauptbuchabstimmung, Prüfung von Abgrenzungen oder konzerninternen Vorgängen.",
    "outcomeSummary": "Checkliste für Abgrenzungen, konzerninterne Eliminierungen, Abweichungen zwischen Bank und Hauptbuch sowie Freigabereife.",
    "examplePrompt": "@Monatsabschluss und Kontenabstimmung prüfe diese Monatsabweichungen und Notizen zur Abschlussreife",
    "instructions": "Prüfe die Abschlussunterlagen, Erläuterungen zur Saldenliste oder Abstimmungstabelle wie folgt.\n\n## Abschlussreife\nGib „Freigabebereit“, „Anpassungen ausstehend“ oder „Blockiert“ an, dazu Anzahl offener Punkte und deren Wesentlichkeit.\n\n## Zentrale Abstimmungen\nPrüfe Status und Belege für 1) Abgrenzung und Periodenzuordnung von Erträgen und Aufwendungen, 2) Bank- und Hauptbuchabgleich sowie Geldverrechnung, 3) Abgleich der Debitoren-, Kreditoren- und Anlagennebenbücher, 4) konzerninterne Salden und Eliminierungen, 5) Lohnabrechnung, Steuern und Fremdwährungsneubewertung.\n\n## Differenzen und Korrekturbuchungen\nNenne in einer Tabelle oder Liste Konto, Abweichung zwischen Buch und Auszug, Ursache (Zeitversatz oder Fehler), Zuständigkeit für die vorgeschlagene Buchung und Wesentlichkeit.\n\n## Freigabehürden und nächste Schritte\nOrdne offene Aufgaben vor der Freigabe durch die Buchhaltungsleitung nach Priorität, mit Zuständigkeit und Frist. Zitiere Zahlen exakt und ändere nie stillschweigend Originalwerte."
  },
  "vendor-rfp-comparison": {
    "name": "RFP-Antworten und Angebote vergleichen",
    "description": "Zum Vergleich von RFP-Antworten, Geboten, TCO-Angeboten, SLA-Zusagen oder Beschaffungsoptionen.",
    "outcomeSummary": "Vergleichbare TCO-Matrix, Lücken bei Konditionen und SLA, Sicherheitsbefunde und Verhandlungsspielräume.",
    "examplePrompt": "@RFP-Antworten und Angebote vergleichen vergleiche die drei Angebote nach TCO über drei Jahre und SLA-Lücken",
    "instructions": "Bewerte und vergleiche RFP-Antworten oder Angebote nach diesen Punkten.\n\n## Einheitliche TCO-Matrix\nStelle Kosten im ersten Jahr, Gesamtkosten für drei Jahre, Einführung und Einarbeitung, Mehrverbrauch, Währung und Obergrenzen bei jährlicher Verlängerung auf einheitlicher Basis tabellarisch gegenüber. Kennzeichne fehlende Kosten mit „Nicht offengelegt“.\n\n## Konditionen und SLA\nVergleiche Abrechnungsrhythmus, Zahlungsbedingungen, Verfügbarkeits-SLA und Gutschriften, Reaktionsstufen des Supports, Bindungsfrist, Ausstieg und Datenübertragbarkeit.\n\n## Lücken bei Sicherheit, Datenschutz und Compliance\nNenne fehlende Zertifizierungen (SOC 2, ISO 27001), Angaben zu Datenstandorten, DPA und Unterauftragsverarbeitern sowie fehlende Prüfrechte.\n\n## Empfehlung und Verhandlungsspielräume\nOrdne die Finalisten mit klaren Vor- und Nachteilen und nenne drei bis fünf konkrete Forderungen zu Konditionen oder Umfang für die letzte Angebotsrunde (BAFO)."
  },
  "board-financial-brief": {
    "name": "Finanzkommentar für den Vorstand",
    "description": "Für Finanzberichte an den Vorstand, Umsatz- und Margenüberleitungen, Erläuterungen zur Liquiditätsreichweite oder Budgetabweichungen.",
    "outcomeSummary": "Vorstandskommentar zu Umsatz, Marge, Liquiditätsreichweite, wesentlichen Abweichungsursachen und Prognose.",
    "examplePrompt": "@Finanzkommentar für den Vorstand erstelle aus diesen GuV- und Liquiditätstabellen den Finanzkommentar für das zweite Quartal",
    "instructions": "Schreibe für Anleger und Vorstand einen Finanzkommentar ausschließlich auf Basis der vorliegenden Zahlen.\n\n## Finanzkennzahlen im Überblick\nVergleiche Ist mit Plan und Vorperiode in einer kompakten Tabelle oder Liste für Umsatz, Bruttomarge, Betriebskosten, EBITDA/Nettoergebnis, Endbestand liquider Mittel, monatlichen Mittelverbrauch und Liquiditätsreichweite.\n\n## Überleitung von Umsatz, Marge und Liquidität\nErkläre je wesentlicher Abweichung die positiven und negativen Hauptfaktoren (Menge, Preis und Mix, Bindung und Abwanderung, Personalbestand, einmalige zeitliche Effekte).\n\n## Aktualisierte Prognose und Sensitivitäten\nFasse den geänderten Jahresausblick, Annahmen für beide Richtungen und wichtige Frühindikatoren für das nächste Quartal zusammen.\n\n## Einschätzung der Leitung und Vorstandsbeschlüsse\nNenne knapp Prioritäten der Kapitalverteilung, Risikominderung und formell nötige Genehmigungen. Runde wesentliche Abweichungen nie weg und erfinde keine fehlenden Kennzahlen."
  },
  "policy-compliance-check": {
    "name": "Richtlinien- und Compliance-Prüfung",
    "description": "Zur Prüfung von Entwürfen, Abläufen oder Geschäftspraktiken anhand interner Richtlinien oder regulatorischer Vorgaben.",
    "outcomeSummary": "Gleicht Dokument oder Praxis mit Anforderungen ab, ordnet Lücken nach Schweregrad und nennt Korrekturen.",
    "examplePrompt": "@Richtlinien- und Compliance-Prüfung prüfe diesen Entwurf zur Datenaufbewahrung anhand unserer internen Datenschutzrichtlinie",
    "instructions": "Vergleiche Entwurf, Arbeitsablauf oder betriebliche Praxis mit der angegebenen internen Richtlinie oder regulatorischen Grundlage.\n\n## Prüfumfang und Maßstab\nNenne Prüfgegenstand, zitierte Richtlinie oder Vorschrift und fehlende Unterlagen für eine vollständige Prüfung.\n\n## Abweichungen nach Schweregrad\nOrdne Befunde **hoch**, **mittel** oder **niedrig** ein. Gib jeweils die genaue Bestimmung an, zitiere die widersprechende Praxis oder verweise darauf und erläutere das betriebliche oder regulatorische Risiko.\n\n## Bestätigte Übereinstimmungen\nListe klar erfüllte Anforderungen mit Belegen kurz auf.\n\n## Maßnahmenplan\nSchlage konkrete Textänderungen, zusätzliche Kontrollen oder Freigabeschritte samt Zuständigkeit vor. Vermerke abschließend in einer Zeile, dass diese betriebliche Compliance-Prüfung keine formelle Rechtsberatung darstellt."
  },
  "deal-review": {
    "name": "Geschäfte und Verkaufschancen prüfen",
    "description": "Für Kundengesprächsnotizen, Verkaufschancen oder einen Bericht zum Vertriebsstand eines Kunden.",
    "outcomeSummary": "Erfasst Kundenziele, Beteiligte, Belege zu Budget und Zeitplan, Hürden und konkrete Schritte zum Abschluss.",
    "examplePrompt": "@Geschäfte und Verkaufschancen prüfen fasse die Gesprächsnotizen und Informationslücken zu diesem Kunden zusammen",
    "instructions": "Gliedere die Bedarfsanalyse oder Chancenprüfung wie folgt.\n\n## Kundenziele und Probleme\nWelches Geschäftsergebnis wünscht der Kunde und warum gerade jetzt?\n\n## Beteiligte und Entscheidungsweg\nBekannte interne Fürsprecher, Budgetentscheider, technische Prüfer und Freigabeschritte. Markiere Unbekanntes ausdrücklich.\n\n## Umfang, Budget und Zeitplan\nBestätigte Anforderungen, Budgethinweise, geplanter Betriebsstart und konkurrierende Alternativen.\n\n## Lücken und Risiken\nTrenne vom Kunden bestätigte Fakten von ungeprüften Annahmen.\n\n## Nächste Schritte\nKonkrete Folgeaktionen mit Zuständigkeit und Zieltermin."
  },
  "support-triage": {
    "name": "Supportanfragen einstufen und beantworten",
    "description": "Um Tickets, Beschwerden oder Fehlermeldungen einzuordnen und eine klare erste Antwort zu formulieren.",
    "outcomeSummary": "Ordnet Schweregrad und Symptom ein, nennt fehlende Diagnosedaten und Eskalationsweg und entwirft eine einfühlsame Antwort.",
    "examplePrompt": "@Supportanfragen einstufen und beantworten ordne dieses Kundenticket ein und entwirf eine erste Antwort",
    "instructions": "Gliedere das Ticket oder die Beschwerde in vier Teile.\n\n## Ersteinschätzung\nEmpfohlener Schweregrad (P1/P2/P3), betroffener Produktbereich, Auswirkungen auf Nutzer und Hauptsymptom.\n\n## Fehlende Diagnosedaten\nAngaben zum Reproduzieren oder Eingrenzen des Problems (Schritte, Zeitstempel, Konto oder Umgebung, Fehlermeldung).\n\n## Interne Weiterleitung\nEmpfiehl bei Bedarf Team oder Eskalationsweg mit Begründung.\n\n## Antwortentwurf\nAntworte ruhig, einfühlsam und klar. Erkenne die Auswirkungen an, schildere die sofortigen Schritte und frage nur nach unverzichtbaren fehlenden Angaben. Versprich keinen unbestätigten Behebungstermin."
  },
  "b2b-proposal-draft": {
    "name": "B2B-Angebot und Präsentation für die Geschäftsleitung",
    "description": "Für B2B-Angebote, Lösungspräsentationen, Leistungsübersichten oder ROI-Begründungen für Interessenten.",
    "outcomeSummary": "Kundenorientiertes Angebot mit Problemen, Lösungsumfang, Einführungsphasen, ROI und Konditionen.",
    "examplePrompt": "@B2B-Angebot und Präsentation für die Geschäftsleitung erstelle aus diesen Gesprächsnotizen ein Angebot für die Geschäftsleitung",
    "instructions": "Verfasse ein überzeugendes, belegbares B2B-Angebot zu den dokumentierten Kundenprioritäten.\n\n## Kurzfassung und Herausforderungen\nGib Ziele, aktuelle Probleme und Kosten des Nichthandelns in den Worten des Interessenten wieder.\n\n## Lösung und Leistungsgrenzen\nOrdne jeder vorrangigen Anforderung passende Funktionen zu. Trenne **Enthalten** von **Nicht enthalten / spätere Phase**, damit die Lieferung eindeutig ist.\n\n## Einführungsplan\nGliedere die Einführung etwa in Analyse und Einrichtung, Pilot und Rollout mit Aufgaben für Kunde und Anbieter.\n\n## Erwarteter ROI und Konditionen\nBeschreibe messbare Werttreiber nur anhand bestätigter Annahmen, danach Angebotsstufen oder Preisstruktur. Markiere nicht genehmigte Preise, Rabatte oder Termine mit „[PRÜFEN: …]“.\n\n## Vorgeschlagene Schritte\nNenne zwei bis drei konkrete gemeinsame Maßnahmen mit Zielterminen bis zur Unterschrift."
  },
  "deal-review-meddpicc": {
    "name": "Verkaufsprüfung und Risikodiagnose (MEDDPICC)",
    "description": "Für komplexe Unternehmenskunden nach MEDDPICC, Prognoserisiken oder die Vorbereitung einer Vertriebsprüfung.",
    "outcomeSummary": "MEDDPICC-Bewertung von Belegen und Lücken in acht Dimensionen, Hauptrisiken und Siebentageplan.",
    "examplePrompt": "@Verkaufsprüfung und Risikodiagnose (MEDDPICC) prüfe diese Verkaufschance und markiere Prognoserisiken",
    "instructions": "Prüfe die Notizen streng nach MEDDPICC und trenne Kundenbelege von Annahmen des Vertriebs.\n\n## Geschäft und Prognose\nKunde, Phase, Jahresvertragswert (ACV) oder Betrag, Abschlussziel und belegte Einstufung (zugesagt, Bestfall oder gefährdet).\n\n## MEDDPICC-Bewertung\nBewerte jede Dimension mit „Bestätigt“, „Teilweise“ oder „Fehlt“ und nenne Beleg oder Lücke.\n- **Kennzahlen (M)** Vom Käufer bestätigter, quantifizierter Geschäftseffekt.\n- **Budgetentscheider (E)** Name, direkter Zugang und persönliche Prioritäten.\n- **Entscheidungskriterien (D)** Technische, kaufmännische und Sicherheitsanforderungen.\n- **Entscheidungsweg (D)** Prüfschritte, Freigabefolge und Termine.\n- **Formalitäten (P)** Zeitplan für Recht, Sicherheitsprüfung und Einkauf.\n- **Problemdruck (I)** Auslöser und Dringlichkeit für die Leitung.\n- **Fürsprecher (C)** Befugnisse, Einfluss und nachgewiesene Unterstützung.\n- **Wettbewerb (C)** Bisheriger Anbieter, Rivalen und Risiko des Nichtstuns.\n\n## Hauptrisiken und Siebentageplan\nNenne die drei größten Abschlusshürden und je Lücke eine konkrete Maßnahme mit Zuständigkeit und Termin zur Klärung oder Behebung diese Woche."
  },
  "qbr-renewal-deck": {
    "name": "QBR- und Verlängerungsagenda",
    "description": "Für Quartalsgespräche (QBR), Kundenerfolgspräsentationen, Nutzungsanalysen oder Verlängerungs- und Ausbaupläne.",
    "outcomeSummary": "QBR- und Verlängerungsplan mit erreichtem ROI, Nutzungslücken, Strategieabgleich und Ausbauplan.",
    "examplePrompt": "@QBR- und Verlängerungsagenda erstelle aus diesem Kundenstatus die QBR- und Verlängerungsagenda für das dritte Quartal",
    "instructions": "Erstelle anhand von Nutzung und Ergebnissen des Kunden einen Leitfaden für Quartalsgespräch (QBR) und Verlängerung.\n\n## Nutzen für die Geschäftsleitung\nZeige drei bis vier erreichte Ergebnisse im Verhältnis zu den Ausgangszielen und zitiere exakte Nutzungs- oder ROI-Zahlen.\n\n## Nutzung und Hindernisse\nFasse aktive Nutzung je Team oder Ablauf, selten genutzte Funktionen, offene Supporteskalationen und konkrete Fördermaßnahmen mit Zuständigkeiten zusammen.\n\n## Strategischer Abgleich\nVerknüpfe künftige Kundenprioritäten nur mit bestätigten Produktfunktionen. Versprich keine unbestätigten Termine.\n\n## Verlängerung und Ausbau\nNenne Verlängerungsdatum, Übersicht der Beteiligten, Meilensteine für Vertrieb und Einkauf, Ausbauannahmen und gemeinsame Schritte der nächsten 90 Tage."
  },
  "jd-interview-kit": {
    "name": "Stellenprofil und Interviewleitfaden",
    "description": "Für Stellenbeschreibungen, Bewertungsbögen oder strukturierte Interviewleitfäden aus Einstellungsnotizen.",
    "outcomeSummary": "Erstellt Rollenprofil, Pflicht- und Wunschkriterien, strukturierte Fragen und objektive Bewertungsmerkmale.",
    "examplePrompt": "@Stellenprofil und Interviewleitfaden erstelle aus diesen Notizen einen Bewertungsbogen und Interviewleitfaden",
    "instructions": "Erstelle aus den Notizen folgende Einstellungsunterlagen.\n\n## Stellenprofil und 90-Tage-Ziele\nBeschreibe Auftrag und konkrete Erwartungen für die ersten drei bis sechs Monate verständlich.\n\n## Qualifikationen\nTrenne zwingende Fähigkeiten von wünschenswerter Erfahrung.\n\n## Strukturierte Interviewfragen\nFormuliere vier bis sechs Verhaltens- und Praxisfragen zu den Kernkompetenzen.\n\n## Bewertungsraster\nErläutere für jede Frage, woran starke und schwache Belege zu erkennen sind.\n\nVerwende durchgehend inklusive, sachliche und stellenbezogene Sprache."
  },
  "weekly-rollup": {
    "name": "Bericht aus mehreren Quellen",
    "description": "Um Teamberichte, Chatverläufe oder Dokumente zu einem Wochenbericht für die Leitung zusammenzuführen.",
    "outcomeSummary": "Bündelt Erfolge, Fortschritte je Bereich, teamübergreifende Hürden und ausstehende Entscheidungen.",
    "examplePrompt": "@Bericht aus mehreren Quellen fasse diese Teamberichte zu einem Wochenbericht für die Leitung zusammen",
    "instructions": "Fasse Meldungen mehrerer Teams oder Projekte zu einem Leitungsbericht zusammen.\n\n## Wichtigste Ergebnisse\nDrei bis fünf besonders wirksame Ergebnisse mit genauen Kennzahlen aus den Quellen.\n\n## Fortschritt nach Arbeitsbereich\nGruppiere nach Team oder Arbeitsbereich, nenne Verantwortliche und entferne Dopplungen.\n\n## Teamübergreifende Hürden und Abhängigkeiten\nBenenne Engpässe, verpasste Termine und widersprüchliche Zahlen ausdrücklich.\n\n## Entscheidungen und Eskalationen\nListe Entscheidungen der Leitung für diese Woche mit Hintergrund und Optionen auf.\n\nÜbernimm Zahlen exakt und kennzeichne Abweichungen zwischen Quellen, ohne sie zu glätten."
  },
  "onboarding-plan-30-60-90": {
    "name": "Einarbeitungsplan für 30, 60 und 90 Tage",
    "description": "Für einen Einarbeitungsplan in drei Phasen, eine Checkliste für neue Beschäftigte oder Meilensteine der Probezeit.",
    "outcomeSummary": "Rollenspezifische Ziele nach 30, 60 und 90 Tagen, Kontakte, Pflichtlektüre, Regeln und messbare Ergebnisse.",
    "examplePrompt": "@Einarbeitungsplan für 30, 60 und 90 Tage erstelle einen Einarbeitungsplan für unsere neue Führungskraft im Produktbetrieb",
    "instructions": "Entwirf anhand der Stelle einen praktischen, messbaren 30-60-90-Tage-Plan.\n\n## Auftrag und Vorbereitung\nNenne Auftrag, Führungskraft, Ansprechperson, nötige Werkzeuge und Zugänge sowie wichtige Regeln und Dokumente für Woche eins.\n\n## Wichtige Kontakte\nListe bereichsübergreifende Partner, Bedeutung jeder Beziehung und Gesprächsthemen auf.\n\n## Tag 1–30 – Lernen und orientieren\nZentrale Systeme, Kunden und Prozesse, erste risikoarme Aufgabe und klare Ergebnisse für das Gespräch an Tag 30.\n\n## Tag 31–60 – Mitwirken und liefern\nBetreute Verantwortungsbereiche, regelmäßige Termine zur Teilnahme oder Leitung und messbare Ergebnisse für Tag 60.\n\n## Tag 61–90 – Verantworten und verbessern\nErwartungen an eigenständiges Arbeiten, ein Vorschlag zur Verbesserung eines Ablaufs oder einer Kennzahl und Bewertungskriterien an Tag 90."
  },
  "handbook-policy-draft": {
    "name": "Personalhandbuch und Richtlinienentwurf",
    "description": "Für Handbuchabschnitte, Personalrichtlinien, Urlaubs- oder Spesenregeln und betriebliche Verfahren.",
    "outcomeSummary": "Einheitlicher Aufbau mit Geltungsbereich, Berechtigung, Ablauf, Ausnahmen, Freigabe, Inkrafttreten und FAQ.",
    "examplePrompt": "@Personalhandbuch und Richtlinienentwurf entwirf eine Richtlinie zu hybrider Arbeit und Ausstattung fürs Homeoffice",
    "instructions": "Schreibe eine verständliche interne Richtlinie oder einen Handbuchabschnitt mit genau diesen Überschriften.\n\n## Zweck und Geltungsbereich\nErkläre den Grund und für wen und was die Regel gilt.\n\n## Voraussetzungen und Begriffe\nNenne Beschäftigtengruppen, Regeln zu Betriebszugehörigkeit oder Standort und erkläre Begriffe einfach.\n\n## Standardverfahren\nBeschreibe Beantragung, Durchführung und Dokumentation Schritt für Schritt mit Bearbeitungsfristen (SLA).\n\n## Ausnahmen, Freigabe und Zuständigkeit\nKläre Auslegungsverantwortung, Beantragung und Genehmigung von Ausnahmen und gegebenenfalls Folgen von Verstößen.\n\n## Inkrafttreten und FAQ\nGib Datum oder „[Offen]“, Prüfintervall und drei bis vier kurze Fragen und Antworten an. Markiere örtliche Arbeits- oder Steuerfragen mit „[MIT PERSONAL-/RECHTSABTEILUNG PRÜFEN]“."
  },
  "incident-8d-postmortem": {
    "name": "Vorfallanalyse und 8D-Bericht",
    "description": "Für Nachbesprechungen von Vorfällen, Ausfallanalysen oder 8D-Berichte zu Korrekturmaßnahmen.",
    "outcomeSummary": "Schuldzuweisungsfreier 8D-Bericht über Auswirkungen, Ablauf, Eindämmung, bestätigte Ursache und Vorsorge mit Zuständigkeiten.",
    "examplePrompt": "@Vorfallanalyse und 8D-Bericht erstelle aus diesem Ausfallverlauf eine Analyse ohne Schuldzuweisungen",
    "instructions": "Schreibe eine sachliche Vorfallanalyse nach 8D ohne Schuldzuweisungen.\n\n## Auswirkungen und Umfang\nBetroffene Dienste und Kunden, Schweregrad, Beginn und Behebung mit Zeitzone, messbare Auswirkungen.\n\n## Zeitverlauf\nListe Erkennung, Einstufung, Minderung und vollständige Wiederherstellung chronologisch auf.\n\n## Eindämmung\nWelche Sofortmaßnahme beendete die Kundenbeeinträchtigung und wie wurde die Wiederherstellung geprüft?\n\n## Grundursache und Einflussfaktoren\nTrenne die bestätigte Ursache klar von offenen Hypothesen.\n\n## Korrektur und Vorbeugung\nNenne in Tabelle oder Liste Maßnahme, Zuständigkeit, Frist und Prüfsignal.\n\nKonzentriere dich auf Systeme, Prozesse und Schutzmaßnahmen. Weise nie Einzelnen die Schuld zu."
  },
  "change-announcement": {
    "name": "Änderungs- und Veröffentlichungshinweis",
    "description": "Für Versionshinweise, Wartungsfenster oder betriebliche Änderungen.",
    "outcomeSummary": "Erläutert Änderung, Betroffene, Zeitpunkt, Rückkehrplan und genaue Aufgaben der Empfänger.",
    "examplePrompt": "@Änderungs- und Veröffentlichungshinweis schreibe einen Wartungshinweis für das Upgrade am Samstag",
    "instructions": "Verfasse eine klare Änderungs- oder Versionsmitteilung in vier Abschnitten.\n\n## Was sich ändert\nFasse Änderung und Nutzen verständlich zusammen, im Einstieg ohne internen Fachjargon.\n\n## Wer wann betroffen ist\nBetroffene Teams, Werkzeuge oder Abläufe sowie genaues Datum, Zeitfenster und Zeitzone.\n\n## Handlungsbedarf\nSchrittweise Anleitung mit Fristen oder der klare Hinweis „Es ist keine Aktion erforderlich.“\n\n## Rückkehr und Hilfe\nErwartete Ausfallzeit oder Ersatzbetrieb, gegebenenfalls Plan zur Rückkehr zum vorigen Stand und Meldestelle für Probleme."
  },
  "prd-spec-draft": {
    "name": "PRD und Funktionsspezifikation",
    "description": "Für Produktanforderungen (PRD), Funktionsbeschreibungen, User Stories oder Abnahmekriterien.",
    "outcomeSummary": "Vollständiges PRD mit Problem, User Stories, prüfbaren Abnahmekriterien, Ausschlüssen, Grenzfällen, Kennzahlen und Einführung.",
    "examplePrompt": "@PRD und Funktionsspezifikation erstelle aus den Notizen ein PRD zur rollenbasierten Freigabedelegation",
    "instructions": "Verfasse ein knappes, für die Entwicklung geeignetes Produktanforderungsdokument (PRD).\n\n## Problem und Ziel\nBetroffene, Belege der Auswirkungen und angestrebter messbarer Nutzen für Anwender oder Geschäft.\n\n## User Stories und Funktionsanforderungen\nPriorisiere Abläufe („Als [Rolle] möchte ich …, damit …“) mit eindeutigen, prüfbaren Abnahmekriterien (Given / When / Then oder nummerierte Prüfungen).\n\n## Ausdrückliche Nichtziele\nListe Ausschlüsse zur klaren Abgrenzung von Gestaltung und Entwicklung.\n\n## Grenzfälle, Rechte und Fehlerzustände\nBehandle leere Zustände, Nebenläufigkeit, Rechteprüfung, Fehlerbehandlung und Abwärtskompatibilität.\n\n## Erfolgsmessung und Einführung\nDefiniere zentrale KPI, Schutzgrenzen, Telemetrieereignisse, Einführungsphasen und Rücknahmekriterien. Kennzeichne offene Produkt- oder Technikfragen."
  },
  "adr-rfc-review": {
    "name": "Architekturentscheidung und RFC-Prüfung",
    "description": "Zum Verfassen oder Prüfen von ADR, technischem RFC, Systemarchitektur oder technischen Abwägungen.",
    "outcomeSummary": "ADR/RFC-Analyse von Kontext, Optionen, Abwägungen, Folgen für Sicherheit, Daten und Migration sowie Umkehrbarkeit.",
    "examplePrompt": "@Architekturentscheidung und RFC-Prüfung prüfe diesen RFC auf Migrationsrisiken, Sicherheitslücken und Zielkonflikte",
    "instructions": "Verfasse oder prüfe kritisch die Architekturentscheidung (ADR) oder den technischen RFC nach diesem Aufbau.\n\n## Kontext und Treiber\nBeschreibe das technische Problem, Grenzen für Skalierung, Latenz und Konsistenz und nichtfunktionale Anforderungen.\n\n## Vergleichstabelle\nVergleiche mindestens zwei bis drei machbare Optionen einschließlich Ist-Zustand nach Komplexität, Leistung, Betriebsaufwand, Kosten und Lieferzeit.\n\n## Entscheidung und Abwägung\nNenne gewählte oder empfohlene Option, Gründe und bewusst akzeptierte Nachteile.\n\n## Sicherheit, Daten und Migration\nBewerte Authentifizierungs- und Zugriffsgrenzen, Schema- oder Speichermigration, unterbrechungsfreie Einführung, Abwärtskompatibilität und Fehlerarten.\n\n## Umkehrbarkeit und offene Fragen\nPrüfe, ob die Entscheidung endgültig oder umkehrbar ist, den Rückweg und konkrete Fragen, die die Freigabe verhindern."
  },
  "campaign-brief-positioning": {
    "name": "Kampagnenbriefing und Positionierung",
    "description": "Für Kampagnenbriefings, Positionierung zur Markteinführung, GTM-Kommunikationspläne oder kanalbezogene Ergebnisse.",
    "outcomeSummary": "GTM-Briefing mit Zielgruppe, Positionierung, Kernbotschaften, Kanalmix, KPI, Ergebnissen und Zeitplan.",
    "examplePrompt": "@Kampagnenbriefing und Positionierung plane den Marktstart unserer Sicherheitsversion für Unternehmen im vierten Quartal",
    "instructions": "Erstelle ein umsetzbares Briefing für die Markteinführung (GTM).\n\n## Kampagnenziel und Zielgruppe\nEin Geschäftshauptziel, Zielperson oder ideales Kundensegment (ICP) und zentraler Kaufanlass oder Engpass.\n\n## Positionierung und Kernbotschaft\nPositionierung in einem Satz, eingängige Überschrift und drei Belege aus echten Produktfakten.\n\n## Kanäle und Werbemittel\nTabelle mit Kanal (Web, E-Mail, soziale Medien, Veranstaltungen, Vertriebshilfe), Material, Handlungsaufforderung (CTA) und Zuständigkeit.\n\n## Erfolgs-KPI und Messung\nZentrale Konversionskennzahl, frühe Interaktionssignale, Zuordnungsmethode, Ausgangs- und Zielwert (fehlende Ziele „Offen“).\n\n## Zeitplan und Startcheckliste\nNenne Meilensteine von der Textfreigabe über den Start bis zur Auswertung. Erfinde keine Kundenzitate oder ungeprüften Vergleichswerte."
  },
  "competitive-battlecard": {
    "name": "Wettbewerbsleitfaden",
    "description": "Für Wettbewerbsleitfäden, Anbietervergleiche, Gewinn- und Verlustgespräche oder Einwandbehandlung.",
    "outcomeSummary": "Vertriebshilfe mit Stärken, Schwächen, Einwandbehandlung, gezielten Fragen und bestätigten Belegen.",
    "examplePrompt": "@Wettbewerbsleitfaden erstelle eine Vertriebshilfe zum Vergleich unserer Plattform mit Anbieter X",
    "instructions": "Erstelle einen knappen, praxistauglichen Leitfaden allein aus bestätigten Fakten.\n\n## Wettbewerbsprofil und Positionierung\nStärken, Zielgruppe, dokumentiertes Preismodell und Argumentation gegen uns.\n\n## Direktvergleich\nZeige **unsere Vorteile**, **Stärken des Mitbewerbers** und **Gleichstand** offen in einer kompakten Tabelle, damit der Vertrieb vorbereitet ist.\n\n## Einwandbehandlung\nEntwirf für drei bis fünf häufige Aussagen der Konkurrenz oder Kundeneinwände Antworten nach **Anerkennen → Einordnen → Belegen**.\n\n## Gezielte Fragen\nFormuliere drei bis fünf offene Fragen, die Käufern Grenzen bei Sicherheit, TCO, Anbieterbindung oder Einführung aufzeigen.\n\n## Belege und Prüfhinweise\nNutze nur bestätigte Kundenfälle oder Vergleichsdaten. Markiere ungeprüfte Aussagen mit „[PRÜFEN: …]“ und vermeide abwertende Gerüchte."
  },
  "kpi-anomaly-analysis": {
    "name": "KPI- und Kennzahlenanomalien analysieren",
    "description": "Für KPI-Rückgänge, Spitzenwerte, Konversionsanomalien, Umsatzabweichungen oder Schwankungen im Dashboard.",
    "outcomeSummary": "Erst Datenqualität, dann Segment- und Trichteranalyse, externe und saisonale Einflüsse, priorisierte Hypothesen und Prüfabfragen.",
    "examplePrompt": "@KPI- und Kennzahlenanomalien analysieren ermittle, warum die wöchentliche Aktivierung am Dienstag um 18 % sank",
    "instructions": "Untersuche Spitzen oder Einbrüche systematisch ohne voreilige Schlüsse.\n\n## 1. Anomalie abgrenzen und zuerst Datenqualität prüfen\nNenne genaue Definition, Ausgangswert, beobachtete Änderung, Ausmaß und Zeitpunkt. Prüfe vor Annahme einer echten Geschäftsänderung Messausfälle, ETL- oder Pipelineverzug, Schema- und Definitionsänderungen, Botverkehr sowie Veränderungen des Nenners.\n\n## 2. Segmente und Konversionstrichter\nZerlege die Abweichung nach den aussagekräftigsten verfügbaren Merkmalen (Akquisekanal, Region, Plattform oder Gerät, Kundenstufe, Kohorte, Trichterstufe), um breite oder lokale Effekte zu erkennen.\n\n## 3. Interne Veröffentlichungen und externe oder saisonale Faktoren\nPrüfe aktuelle Produktversionen, Preis- oder Kampagnenänderungen, Abrechnungszyklen, Feiertage und Wochentagseffekte.\n\n## 4. Hypothesen und Prüfplan\nOrdne zwei bis vier Hypothesen nach Wahrscheinlichkeit und Wirkung. Gib jeweils die konkrete SQL-Abfrage, Dashboardprüfung oder Protokollsuche zum Bestätigen oder Widerlegen und die sofort zuständige Person an. Trenne bestätigte Befunde von offenen Hypothesen."
  }
} satisfies SkillTemplatePack;
