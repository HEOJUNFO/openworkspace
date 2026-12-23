import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Resum del projecte",
    "description": "Quan es demana un resum de l’estat, els avenços, els riscos o els passos següents d’un projecte.",
    "outcomeSummary": "Informe amb quatre apartats fixos sobre l’estat, la feina feta, els passos següents amb responsables i dates, i els riscos i les decisions.",
    "examplePrompt": "@Resum del projecte resumeix els avenços d’aquesta setmana",
    "instructions": "Resumeix el projecte amb aquests quatre títols exactes.\n\n## Estat\nIndica en una línia si el projecte avança segons el pla, està en risc o se’n desvia i per què.\n\n## Feina feta\nEnumera breument les tasques acabades des de la darrera actualització.\n\n## Passos següents\nEnumera les fites properes amb la persona responsable i la data prevista de cadascuna si consten a la font. Si hi falten dades, escriu «Per determinar» sense fer suposicions.\n\n## Riscos i decisions pendents\nEnumera els riscos o decisions i qui hi ha de dir la seva. Si no n’hi ha, escriu «Cap».\n\nConserva literalment els noms, les xifres i les dates. Omet allò que la font no justifiqui."
  },
  "meeting-actions": {
    "name": "Acta i tasques",
    "description": "Quan es demana una acta, un resum ràpid o les tasques d’una trucada, unes notes o un fil.",
    "outcomeSummary": "Decisions clau, tasques amb responsable i termini i qüestions obertes, sense inventar fets.",
    "examplePrompt": "@Acta i tasques extreu les decisions i tasques d’aquestes notes",
    "instructions": "Converteix les notes, la transcripció o el fil en una acta clara seguint aquest ordre.\n\n## Resum\nExplica en una o dues frases de què s’ha parlat i el resultat principal.\n\n## Decisions clau\nNumera les decisions confirmades. Si no se n’ha pres cap de definitiva, escriu «No consten decisions».\n\n## Tasques\nFes una llista de punts amb el format «[Responsable] — [Acció] (Termini: [data o per determinar])». Assigna només responsables i dates explícits a la font.\n\n## Qüestions obertes\nIndica les preguntes sense resoldre o els temes que encara requereixen aportacions.\n\nConserva exactament els noms, les xifres i les dates. No inventis compromisos ni fets absents de la font."
  },
  "external-reply": {
    "name": "Esborrany de resposta externa",
    "description": "Quan es demana redactar una resposta per correu o missatge per a un client, soci o altre destinatari extern.",
    "outcomeSummary": "Punts clau, dades pendents de verificació interna i un esborrany professional a punt per revisar.",
    "examplePrompt": "@Esborrany de resposta externa respon a la pregunta del client sobre les dates de lliurament",
    "instructions": "Prepara una resposta externa per revisar amb tres apartats.\n\n## Punts clau de la resposta\nRespon a les preguntes del destinatari en dos a quatre punts breus.\n\n## Verificació interna prèvia\nEnumera els preus, terminis, SLA, polítiques o detalls tècnics que cal confirmar internament abans de l’enviament. Si tot està verificat, escriu «Res pendent».\n\n## Esborrany de resposta per revisar\nEscriu una resposta cortesa, clara i professional en la llengua del destinatari. Marca els detalls sense confirmar amb «[CAL VERIFICAR: …]» sense fer suposicions. No prometis descomptes, condicions legals ni dates fermes sense aprovació."
  },
  "shorten-polish": {
    "name": "Escurça i poleix",
    "description": "Quan es demana escurçar, condensar o polir un text sense perdre dades.",
    "outcomeSummary": "Redueix la llargada a la meitat aproximadament, conserva fets, xifres, dates i to, i retorna directament el text final.",
    "examplePrompt": "@Escurça i poleix converteix aquesta actualització en una nota breu i clara",
    "instructions": "Escurça i poleix el text fins que tingui aproximadament la meitat de la llargada original.\n\n- Mantén intactes tots els fets, noms, números, dates i compromisos.\n- Respecta el to i la intenció originals de l’autor.\n- Elimina repeticions, circumloquis, frases de farciment i preàmbuls llargs.\n- Prioritza les frases curtes i les paraules planeres i directes.\n\nRetorna directament el text final revisat sense introducció, etiquetes ni comentaris."
  },
  "executive-pyramid-memo": {
    "name": "Nota executiva piramidal (SCQA)",
    "description": "Per redactar notes executives, informes de decisió SCQA, propostes per a la direcció o recomanacions d’una pàgina.",
    "outcomeSummary": "Nota SCQA d’una pàgina amb la decisió demanada al principi, les proves, els riscos i les concessions.",
    "examplePrompt": "@Nota executiva piramidal (SCQA) converteix aquests apunts en un informe de decisió d’una pàgina per a la direcció",
    "instructions": "Redacta una nota executiva seguint el principi de la piràmide i l’esquema SCQA. Comença per la resposta i limita’t a una pàgina (menys de 400 paraules).\n\n## Decisió demanada\nIndica en dues frases com a màxim la recomanació o decisió concreta, qui l’ha d’aprovar i abans de quina data.\n\n## Context (SCQA)\n- **Situació** — Fets de partida acceptats per tothom.\n- **Complicació** — Què ha canviat, ha fallat o ha creat urgència.\n- **Pregunta** — L’única qüestió central que ha de resoldre la direcció.\n- **Resposta** — El camí recomanat en una frase ferma.\n\n## Arguments principals\nAgrupa les proves en tres punts excloents i exhaustius (MECE). Comença cadascun amb la conclusió i afegeix-hi xifres exactes o fets de la font.\n\n## Riscos, concessions i alternatives\nIndica la concessió principal, la millor alternativa descartada i el motiu, i mesures concretes per reduir els riscos. Marca els indicadors que faltin amb «[CAL VERIFICAR: …]» sense estimar-los."
  },
  "internal-comms-update": {
    "name": "Anunci intern i novetats per a tota la plantilla",
    "description": "Per redactar anuncis, novetats per a la reunió general, notícies de l’organització o circulars amb preguntes freqüents.",
    "outcomeSummary": "Titular clar, canvis, persones afectades, data d’entrada en vigor, accions i preguntes freqüents.",
    "examplePrompt": "@Anunci intern i novetats per a tota la plantilla redacta un anunci per a la reunió general sobre els nous objectius del tercer trimestre",
    "instructions": "Redacta un anunci intern clar i entenedor per a la plantilla seguint aquesta estructura.\n\n## Titular i resum\nUn titular breu i dues frases per copsar la notícia en deu segons.\n\n## Què canvia i per què\nExplica el canvi sense argot i relaciona’l amb les prioritats de l’empresa o de l’equip.\n\n## A qui afecta i des de quan\nIndica els equips, les seus o els llocs de treball afectats, les dates exactes d’entrada en vigor i les fites de transició.\n\n## Què has de fer\nNumera els passos amb terminis i enllaços o responsables. Si no cal actuar, escriu «No has de fer res».\n\n## Preguntes freqüents (FAQ)\nRespon amb franquesa entre 3 i 5 dubtes pràctics del personal i indica un canal per a altres consultes. No inventis dates ni compromisos sobre polítiques."
  },
  "expense-quote-check": {
    "name": "Revisió de despeses i pressupostos",
    "description": "Per detectar errors de càlcul i omissions en despeses, factures, ofertes de proveïdors o taules pressupostàries.",
    "outcomeSummary": "Comprova càlculs per partida, impostos, divises, rebuts i condicions que falten, i enumera anomalies.",
    "examplePrompt": "@Revisió de despeses i pressupostos revisa els càlculs i les condicions que falten en aquesta oferta del proveïdor",
    "instructions": "Revisa el full de despeses, la factura o l’oferta del proveïdor i presenta els resultats així.\n\n## Totals i càlculs\nComprova quantitats, preus unitaris, subtotals, descomptes, tipus impositius, moneda i total general. Cita les xifres exactes i assenyala discrepàncies.\n\n## Dades absents o poc clares\nIndica dates, dades del proveïdor, identificadors fiscals, vigència, condicions de pagament, límits de l’abast o justificants obligatoris que faltin.\n\n## Polítiques i pressupost\nDestaca càrrecs inusuals, partides duplicades o que requereixin aprovació.\n\n## Preguntes abans d’aprovar\nEnumera breument les consultes per al sol·licitant o proveïdor. No modifiquis les xifres originals sense indicar-ho."
  },
  "contract-risk-brief": {
    "name": "Resum de riscos contractuals",
    "description": "Per extreure condicions comercials i clàusules de risc d’un contracte, MSA, SLA o NDA.",
    "outcomeSummary": "Resumeix condicions, destaca riscos de responsabilitat, propietat intel·lectual, renovació i resolució, i enumera preguntes per a l’equip jurídic.",
    "examplePrompt": "@Resum de riscos contractuals destaca les condicions comercials clau i els riscos d’aquest acord",
    "instructions": "Prepara un resum estructurat per a les àrees comercial i jurídica.\n\n## Condicions comercials\nParts, abast, tarifes, calendari de pagaments, durada i mecanismes de renovació.\n\n## Clàusules de risc per revisar\nAssenyala les clàusules rellevants amb referències exactes als apartats quan sigui possible. Inclou límits de responsabilitat, indemnització, titularitat de la propietat intel·lectual, confidencialitat i tractament de dades, canvis unilaterals, exclusivitat i drets de resolució.\n\n## Preguntes per a l’equip jurídic i la contrapart\nOrdena per impacte les peticions concretes de modificació o aclariment.\n\nAcaba amb una línia que indiqui que és un resum operatiu i que no constitueix assessorament jurídic formal."
  },
  "monthly-close-reconciliation": {
    "name": "Tancament mensual i conciliació",
    "description": "Per preparar el tancament mensual, conciliar el llibre major, revisar meritacions o auditar operacions intragrup.",
    "outcomeSummary": "Llista de tancament amb meritacions, eliminacions intragrup, diferències entre banc i major i estat d’aprovació.",
    "examplePrompt": "@Tancament mensual i conciliació revisa aquestes diferències de final de mes i les notes de preparació del tancament",
    "instructions": "Audita el dossier de tancament, les notes del balanç de comprovació o el full de conciliació segons aquests apartats.\n\n## Preparació del tancament\nIndica «A punt per aprovar», «Ajustos pendents» o «Blocat», nombre de qüestions obertes i resum de la importància relativa.\n\n## Controls de conciliació\nVerifica estat i justificants de 1) meritació i tall d’ingressos i despeses, 2) conciliació banc-major i compensació d’efectiu, 3) quadratura dels auxiliars de clients, proveïdors i immobilitzat, 4) saldos i eliminacions intragrup, 5) nòmines, impostos i revaloració de divises.\n\n## Diferències i assentaments d’ajust\nEn una taula o llista, indica compte, diferència entre major i extracte, causa (desfasament o error), responsable de l’assentament proposat i indicador de materialitat.\n\n## Obstacles i passos següents\nPrioritza les tasques prèvies al vistiplau del responsable comptable, amb responsables i terminis. Reprodueix les xifres exactes sense alterar-les en silenci."
  },
  "vendor-rfp-comparison": {
    "name": "Comparació de respostes a RFP i ofertes",
    "description": "Per comparar respostes a RFP, licitacions, ofertes de TCO, compromisos de SLA o opcions de compra.",
    "outcomeSummary": "Matriu de TCO normalitzat, diferències comercials i de SLA, observacions de seguretat i punts de negociació.",
    "examplePrompt": "@Comparació de respostes a RFP i ofertes compara el TCO a tres anys i les diferències de SLA d’aquestes tres ofertes",
    "instructions": "Avalua i compara les respostes a RFP o les ofertes de proveïdors segons aquests apartats.\n\n## Matriu de TCO normalitzat\nCompara en una taula amb criteris uniformes el primer any, cost total a tres anys, implantació i posada en marxa, excés d’ús, moneda i límits de renovació anual. Marca els costos absents amb «No divulgat».\n\n## Condicions comercials i SLA\nCompara cicle de facturació, pagaments, SLA de disponibilitat i crèdits de servei, nivells de resposta del suport, permanència, sortida i portabilitat de dades.\n\n## Mancances de seguretat, privadesa i compliment\nIndica certificacions absents (SOC 2, ISO 27001), informació que falti sobre residència de dades, DPA i subencarregats o drets d’auditoria absents.\n\n## Recomanació i negociació\nOrdena els finalistes explicant les concessions i enumera de 3 a 5 peticions concretes sobre condicions o abast per a la ronda d’oferta final (BAFO)."
  },
  "board-financial-brief": {
    "name": "Comentari financer per al consell",
    "description": "Per redactar resums financers, explicar variacions d’ingressos i marge, autonomia de caixa o desviacions pressupostàries.",
    "outcomeSummary": "Informe al consell sobre canvis d’ingressos, marge i autonomia de caixa, causes de desviació i previsions.",
    "examplePrompt": "@Comentari financer per al consell redacta el comentari financer del segon trimestre amb aquestes taules de resultats i tresoreria",
    "instructions": "Redacta un comentari per als inversors i el consell basat exclusivament en les xifres facilitades.\n\n## Panorama financer\nCompara les dades reals amb el pla i el període anterior en una taula breu o llista d’ingressos, marge brut, despeses operatives, EBITDA/benefici net, caixa final, consum mensual i autonomia de caixa.\n\n## Variació d’ingressos, marge i caixa\nExplica els factors positius i negatius de cada diferència significativa (volum, preu i composició, retenció i baixes, plantilla, desfasaments puntuals).\n\n## Previsió actualitzada i sensibilitats\nResumeix els canvis en les perspectives anuals, els supòsits a l’alça i a la baixa i els indicadors avançats per al trimestre vinent.\n\n## Comentaris de direcció i peticions al consell\nExposa breument les prioritats d’assignació de capital, les mesures de mitigació i les aprovacions formals necessàries. No amaguis diferències significatives amb arrodoniments ni inventis indicadors absents."
  },
  "policy-compliance-check": {
    "name": "Revisió de polítiques i mancances de compliment",
    "description": "Per auditar esborranys, fluxos de treball o pràctiques segons les polítiques internes o la normativa.",
    "outcomeSummary": "Contrasta el document o la pràctica amb els requisits, ordena les mancances per gravetat i enumera correccions.",
    "examplePrompt": "@Revisió de polítiques i mancances de compliment contrasta aquest esborrany de conservació de dades amb la nostra política interna de privadesa",
    "instructions": "Compara l’esborrany, el flux o la pràctica amb la política interna o el marc normatiu citat.\n\n## Abast i referència\nIdentifica l’element revisat, la política o norma de referència i els materials que faltin per a una verificació completa.\n\n## Registre de mancances per gravetat\nAgrupa les troballes en gravetat **alta**, **mitjana** i **baixa**. Per a cada mancança, cita la clàusula exacta, reprodueix o referencia la pràctica en conflicte i explica el risc operatiu o normatiu.\n\n## Compliments confirmats\nEnumera breument els requisits clarament complerts amb les proves corresponents.\n\n## Pla de correcció\nProposa canvis de redactat, controls addicionals o passos d’aprovació concrets amb un responsable suggerit. Acaba amb una línia indicant que la revisió operativa de compliment no constitueix assessorament jurídic formal."
  },
  "deal-review": {
    "name": "Revisió de negocis i oportunitats",
    "description": "Per revisar notes de descoberta del client, oportunitats comercials o avenços de vendes d’un compte.",
    "outcomeSummary": "Recull objectius, parts interessades, indicis de pressupost i terminis, obstacles i accions per avançar la venda.",
    "examplePrompt": "@Revisió de negocis i oportunitats resumeix les notes de descoberta i les mancances d’aquest compte",
    "instructions": "Organitza l’anàlisi del client o la revisió de l’oportunitat així.\n\n## Objectius i problemes del client\nQuin resultat empresarial busca i per què ara.\n\n## Participants i decisió\nPromotors interns coneguts, responsable del pressupost, avaluadors tècnics i passos d’aprovació. Indica les incògnites.\n\n## Abast, pressupost i terminis\nRequisits confirmats, indicis de pressupost, data prevista de posada en marxa i alternatives competidores.\n\n## Mancances i riscos\nDistingeix els fets confirmats pel client de les hipòtesis sense verificar.\n\n## Passos següents\nAccions concretes de seguiment amb responsable i data objectiu."
  },
  "support-triage": {
    "name": "Classificació i resposta de suport",
    "description": "Per classificar incidències, queixes o informes de problemes i redactar una primera resposta clara.",
    "outcomeSummary": "Classifica gravetat i símptoma, detecta dades de diagnòstic que falten i vies d’escalat i prepara una resposta empàtica.",
    "examplePrompt": "@Classificació i resposta de suport classifica aquest tiquet de client i redacta una primera resposta",
    "instructions": "Classifica el tiquet o la reclamació en quatre apartats.\n\n## Resum de classificació\nGravetat suggerida (P1/P2/P3), àrea del producte afectada, impacte en els usuaris i símptoma principal.\n\n## Dades de diagnòstic que falten\nDetalls per reproduir o aïllar el problema (passos, marques de temps, compte o entorn, missatge d’error).\n\n## Derivació interna\nQuan calgui, recomana equip o via d’escalat i explica’n el motiu.\n\n## Esborrany per al client\nRespon amb calma, empatia i claredat. Reconeix l’impacte, indica les accions immediates i demana només les dades imprescindibles que faltin. No prometis terminis de resolució sense confirmar."
  },
  "b2b-proposal-draft": {
    "name": "Proposta B2B i presentació executiva",
    "description": "Per redactar ofertes B2B, presentar solucions, resumir l’abast o justificar el ROI davant d’un client potencial.",
    "outcomeSummary": "Proposta centrada en el client amb problemes, abast, calendari per fases, ROI i resum comercial.",
    "examplePrompt": "@Proposta B2B i presentació executiva prepara una proposta executiva amb aquestes notes de descoberta",
    "instructions": "Redacta una proposta B2B convincent i fonamentada en les prioritats documentades del client.\n\n## Resum executiu i repte del client\nDescriu objectius, problemes actuals i cost de no actuar amb les paraules del client potencial.\n\n## Solució i límits de l’abast\nVincula cada requisit prioritari amb les capacitats. Distingeix **Inclòs** d’**Exclòs / fase futura** per evitar ambigüitats en el lliurament.\n\n## Calendari per fases\nDivideix la implantació en etapes clares (anàlisi i configuració, pilot, desplegament) amb responsabilitats del client i el proveïdor.\n\n## ROI previst i resum comercial\nExposa fonts de valor mesurable només amb supòsits verificats i després nivells d’oferta o estructura de preus. Marca preus, descomptes o dates sense aprovar amb «[CAL VERIFICAR: …]».\n\n## Passos següents proposats\nProposa dues o tres accions conjuntes concretes amb dates objectiu per arribar a la signatura."
  },
  "deal-review-meddpicc": {
    "name": "Revisió d’oportunitat i diagnòstic de riscos (MEDDPICC)",
    "description": "Per avaluar vendes empresarials complexes amb MEDDPICC, detectar riscos de previsió o preparar una revisió comercial.",
    "outcomeSummary": "Fitxa MEDDPICC de proves i mancances en vuit dimensions, riscos principals i pla de set dies.",
    "examplePrompt": "@Revisió d’oportunitat i diagnòstic de riscos (MEDDPICC) audita aquesta oportunitat empresarial i assenyala riscos de previsió",
    "instructions": "Examina les notes amb rigor segons MEDDPICC i separa les proves del client de les suposicions comercials.\n\n## Resum i previsió\nCompte, fase, valor anual del contracte (ACV) o import, data objectiu de tancament i previsió fonamentada (compromesa, optimista o en risc).\n\n## Fitxa MEDDPICC\nQualifica cada dimensió de «Verificada», «Parcial» o «Absent» amb proves concretes o una mancança explícita.\n- **Mètriques (M)** Impacte quantificat confirmat pel comprador.\n- **Decisor econòmic (E)** Nom del responsable del pressupost, accés directe i prioritats personals.\n- **Criteris (D)** Requisits tècnics, comercials i de seguretat.\n- **Decisió (D)** Validacions, ordre d’aprovació i dates.\n- **Tràmits (P)** Calendari jurídic, de seguretat i compres.\n- **Problema (I)** Fet desencadenant i urgència directiva.\n- **Promotor (C)** Poder, influència i suport demostrat.\n- **Competència (C)** Proveïdor actual, rivals i risc d’inacció.\n\n## Riscos i pla de set dies\nEnumera els tres obstacles principals i accions concretes amb responsable i data per verificar o resoldre cada mancança aquesta setmana."
  },
  "qbr-renewal-deck": {
    "name": "Esquema de QBR i renovació",
    "description": "Per preparar una revisió trimestral (QBR), presentació d’èxit del client, anàlisi d’adopció o pla de renovació i ampliació.",
    "outcomeSummary": "Esquema de QBR i renovació amb ROI assolit, mancances d’adopció, encaix amb el full de ruta i ampliació.",
    "examplePrompt": "@Esquema de QBR i renovació prepara l’agenda de QBR del tercer trimestre i renovació amb aquest resum del client",
    "instructions": "Prepara un esquema de revisió trimestral (QBR) i renovació segons l’ús i els resultats del client.\n\n## Resum executiu del valor\nDestaca de 3 a 4 resultats assolits segons els objectius inicials i cita xifres exactes d’ús o ROI de la font.\n\n## Adopció i obstacles\nResumeix l’ús actiu per equip o flux, funcions infrautilitzades, incidències escalades pendents i accions concretes de capacitació amb responsables.\n\n## Encaix amb el full de ruta\nVincula les properes prioritats només a capacitats confirmades del producte. No prometis dates sense confirmar.\n\n## Renovació i ampliació\nIndica data de renovació, mapa de participants, fites comercials i de compres, hipòtesis d’ampliació i accions conjuntes per als propers 90 dies."
  },
  "jd-interview-kit": {
    "name": "Descripció del lloc i material d’entrevista",
    "description": "Per redactar una descripció del lloc, fitxa d’avaluació o guia d’entrevista estructurada a partir de notes de selecció.",
    "outcomeSummary": "Resum del lloc, requisits imprescindibles i desitjables, preguntes estructurades i criteris objectius.",
    "examplePrompt": "@Descripció del lloc i material d’entrevista prepara una fitxa d’avaluació i una guia d’entrevista amb aquestes notes de selecció",
    "instructions": "Crea material de selecció amb les notes del lloc i aquest esquema.\n\n## Resum i resultats a 90 dies\nExplica amb senzillesa la missió i els resultats concrets esperats els primers 3 a 6 mesos.\n\n## Requisits\nSepara les capacitats imprescindibles de l’experiència desitjable.\n\n## Preguntes d’entrevista estructurada\nFormula entre 4 i 6 preguntes de comportament i situacions pràctiques vinculades a les competències clau.\n\n## Rúbrica d’avaluació\nIndica per a cada pregunta què constitueix una prova sòlida o feble.\n\nUtilitza sempre llenguatge inclusiu, objectiu i relacionat amb el lloc."
  },
  "weekly-rollup": {
    "name": "Resum de diverses fonts",
    "description": "Per reunir novetats d’equips, fils de xat o documents en un informe setmanal per a la direcció.",
    "outcomeSummary": "Integra assoliments, avenços per línia de treball, bloquejos entre equips i decisions necessàries.",
    "examplePrompt": "@Resum de diverses fonts combina aquestes novetats en un informe setmanal per a la direcció",
    "instructions": "Reuneix novetats d’equips o projectes en un únic informe per a la direcció.\n\n## Resultats destacats\nEntre 3 i 5 resultats de més impacte amb mètriques exactes de les fonts.\n\n## Progrés per línia de treball\nAgrupa per equip o línia de treball, indica responsables i elimina duplicats.\n\n## Bloquejos i dependències entre equips\nIndica explícitament colls d’ampolla, retards i xifres contradictòries.\n\n## Decisions i assumptes que cal elevar\nEnumera decisions de la direcció per a aquesta setmana amb context i opcions.\n\nMantén les xifres originals i assenyala les diferències entre fonts sense dissimular-les."
  },
  "onboarding-plan-30-60-90": {
    "name": "Pla d’incorporació de 30, 60 i 90 dies",
    "description": "Per crear un pla d’incorporació per fases, una llista per a noves contractacions o fites del període de prova.",
    "outcomeSummary": "Fites del lloc als 30, 60 i 90 dies, mapa de contactes, lectures i polítiques obligatòries i resultats mesurables.",
    "examplePrompt": "@Pla d’incorporació de 30, 60 i 90 dies prepara un pla per a la nova responsable sènior d’operacions de producte",
    "instructions": "Crea amb les dades del lloc un pla d’incorporació pràctic i mesurable de 30, 60 i 90 dies.\n\n## Missió i preparatius\nResumeix missió, responsable, persona de suport, eines i accessos i polítiques o documents per llegir la primera setmana.\n\n## Contactes clau\nEnumera col·laboradors d’altres àrees, per què importa cada relació i temes de conversa.\n\n## Dies 1–30 — Aprendre i orientar-se\nSistemes, clients i processos per estudiar, primera tasca de baix risc i resultats concrets de la revisió del dia 30.\n\n## Dies 31–60 — Contribuir i lliurar\nResponsabilitats supervisades, activitats periòdiques on participar o que cal dirigir i lliurables mesurables del dia 60.\n\n## Dies 61–90 — Assumir i millorar\nResponsabilitats autònomes, una millora de procés o mètrica per proposar i criteris de revisió del dia 90."
  },
  "handbook-policy-draft": {
    "name": "Esborrany de manual i política de personal",
    "description": "Per redactar apartats del manual, polítiques de recursos humans, guies de permisos o despeses i procediments laborals.",
    "outcomeSummary": "Estructura comuna amb abast, requisits, passos, excepcions, responsable d’aprovació, vigència i preguntes freqüents.",
    "examplePrompt": "@Esborrany de manual i política de personal redacta una política de treball híbrid i equips de teletreball",
    "instructions": "Redacta una política interna o apartat del manual amb llenguatge senzill i aquests títols exactes.\n\n## Finalitat i abast\nExplica el motiu i a qui o què s’aplica.\n\n## Requisits i definicions\nEspecifica categories de personal, regles d’antiguitat o ubicació i defineix els termes amb claredat.\n\n## Procediment estàndard\nDetalla com sol·licitar, executar i registrar accions pas a pas, amb terminis de tramitació (SLA).\n\n## Excepcions, aprovació i governança\nIndica qui interpreta la política, com es demanen i aproven excepcions i les conseqüències de l’incompliment quan escaigui.\n\n## Entrada en vigor i preguntes freqüents\nIndica data o «[Per determinar]», freqüència de revisió i entre 3 i 4 preguntes amb respostes breus. Marca qüestions laborals o fiscals de cada jurisdicció amb «[CAL VERIFICAR AMB RECURSOS HUMANS/ASSESSORIA JURÍDICA]»."
  },
  "incident-8d-postmortem": {
    "name": "Anàlisi d’incidents i informe 8D",
    "description": "Per analitzar incidents, revisar interrupcions o preparar un informe de mesures correctives 8D.",
    "outcomeSummary": "Anàlisi 8D sense culpes amb impacte, cronologia, contenció, causa verificada i prevenció amb responsables.",
    "examplePrompt": "@Anàlisi d’incidents i informe 8D converteix aquesta cronologia de la interrupció en una anàlisi sense culpes",
    "instructions": "Redacta una anàlisi de l’incident basada en fets i sense culpar ningú segons el mètode 8D.\n\n## Impacte i abast\nServeis i clients afectats, gravetat, inici i resolució amb fus horari i impacte mesurable.\n\n## Cronologia\nEnumera per ordre detecció, classificació, mitigació i recuperació total.\n\n## Contenció\nIndica l’acció immediata que va aturar l’impacte al client i com es va verificar la recuperació.\n\n## Causa arrel i factors contribuents\nDistingeix clarament la causa verificada de les hipòtesis obertes.\n\n## Accions correctives i preventives\nEn taula o llista, inclou acció, responsable, data límit i indicador de verificació.\n\nCentra’t en sistemes, processos i salvaguardes, sense culpar persones."
  },
  "change-announcement": {
    "name": "Avís de canvis i versions",
    "description": "Per redactar notes de versió, avisos de manteniment o anuncis de canvis operatius.",
    "outcomeSummary": "Explica el canvi, afectats, horari, pla de reversió i accions exactes dels destinataris.",
    "examplePrompt": "@Avís de canvis i versions redacta un avís de manteniment per a l’actualització de dissabte",
    "instructions": "Redacta un avís clar de canvi o llançament en quatre apartats.\n\n## Què canvia\nResumeix el canvi i els avantatges en llenguatge senzill, sense argot intern a l’inici.\n\n## A qui afecta i quan\nEquips, eines o fluxos afectats, data exacta, franja horària i fus horari.\n\n## Acció necessària\nIndica els passos i terminis o escriu «No cal fer cap acció».\n\n## Reversió i suport\nIndica la interrupció prevista o el funcionament alternatiu, el pla de reversió si cal i on comunicar problemes."
  },
  "prd-spec-draft": {
    "name": "PRD i especificació funcional",
    "description": "Per redactar requisits de producte (PRD), especificacions, històries d’usuari o criteris d’acceptació.",
    "outcomeSummary": "PRD complet amb problema, històries, criteris verificables, exclusions, casos límit, mètriques i desplegament.",
    "examplePrompt": "@PRD i especificació funcional redacta un PRD de delegació d’aprovacions per rol amb aquestes notes",
    "instructions": "Redacta un document de requisits de producte (PRD) concís i a punt per a enginyeria.\n\n## Problema i objectiu\nQui té el problema, proves de l’impacte i resultat mesurable d’usuari o negoci que es busca.\n\n## Històries i requisits funcionals\nPrioritza els fluxos («Com a [rol], vull … per …») amb criteris d’acceptació inequívocs i verificables (Given / When / Then o comprovacions numerades).\n\n## Exclusions explícites\nEnumera què queda fora per delimitar disseny i enginyeria.\n\n## Casos límit, permisos i fallades\nInclou estats buits, concurrència, comprovació de permisos, gestió d’errors i compatibilitat amb versions anteriors.\n\n## Mètriques d’èxit i desplegament\nDefineix KPI principals, límits de seguretat, esdeveniments de telemetria, fases i condicions de reversió. Assenyala els dubtes de producte i tècnics pendents."
  },
  "adr-rfc-review": {
    "name": "Decisió d’arquitectura i revisió d’RFC",
    "description": "Per redactar o revisar un ADR, una RFC tècnica, un disseny d’arquitectura o una comparació d’alternatives tècniques.",
    "outcomeSummary": "Anàlisi d’ADR/RFC amb context, matriu d’opcions, contrapartides, seguretat, dades, migració i reversibilitat.",
    "examplePrompt": "@Decisió d’arquitectura i revisió d’RFC revisa els riscos de migració, mancances de seguretat i contrapartides d’aquesta RFC",
    "instructions": "Redacta o revisa críticament el registre de decisió d’arquitectura (ADR) o la RFC tècnica amb aquest esquema.\n\n## Context i factors d’arquitectura\nExposa el problema, límits d’escala, latència i coherència, i requisits no funcionals.\n\n## Taula comparativa\nCompara almenys 2 o 3 opcions viables, inclosa la situació actual, per complexitat, rendiment, càrrega operativa, cost i termini.\n\n## Decisió i contrapartides\nIndica l’opció escollida o recomanada, per què guanya i els inconvenients acceptats conscientment.\n\n## Seguretat, dades i migració\nAvalua límits d’autenticació i accés, migracions d’esquema o emmagatzematge, desplegament sense interrupció, retrocompatibilitat i modes de fallada.\n\n## Reversibilitat i preguntes pendents\nValora si la decisió és irreversible o reversible, la via de reversió i les preguntes concretes que n’impedeixen l’aprovació."
  },
  "campaign-brief-positioning": {
    "name": "Resum i posicionament de campanya",
    "description": "Per preparar una campanya, posicionar un llançament, planificar missatges GTM o lliurables per canal.",
    "outcomeSummary": "Pla GTM amb públic, posicionament, eixos de comunicació, canals, KPI, lliurables i calendari.",
    "examplePrompt": "@Resum i posicionament de campanya prepara el llançament de la nostra versió de seguretat empresarial del quart trimestre",
    "instructions": "Prepara un pla executable de campanya de sortida al mercat (GTM).\n\n## Objectiu i públic\nUn objectiu comercial principal, perfil o segment ideal (ICP) i desencadenant de compra o problema principal.\n\n## Posicionament i missatge central\nPosicionament en una frase, titular atractiu i 3 arguments basats en fets del producte.\n\n## Canals i peces creatives\nTaula amb canal (web, correu, xarxes, esdeveniments, suport comercial), material, crida a l’acció (CTA) i responsable.\n\n## KPI i mesura de l’èxit\nConversió principal, primers senyals d’interacció, mètode d’atribució, referència i fita («Per determinar» si falta).\n\n## Calendari i llista de llançament\nFites des del tancament del text fins al llançament i balanç posterior. No inventis cites de clients ni afirmacions comparatives sense verificar."
  },
  "competitive-battlecard": {
    "name": "Fitxa competitiva",
    "description": "Per crear fitxes competitives, comparatives, guions de vendes guanyades o perdudes i respostes a objeccions.",
    "outcomeSummary": "Fitxa comercial amb punts forts i febles, guions, preguntes reveladores i proves verificades.",
    "examplePrompt": "@Fitxa competitiva crea una fitxa de vendes comparant la nostra plataforma amb el competidor X",
    "instructions": "Crea una fitxa breu i pràctica només amb fets verificats.\n\n## Perfil i posicionament\nOn destaca el competidor, el seu segment, els preus documentats i els arguments contra nosaltres.\n\n## Comparació directa\nMatriu breu i sincera dels **nostres avantatges**, **els seus punts forts** i **àrees d’igualtat** per evitar sorpreses.\n\n## Guions davant objeccions\nPer a les 3–5 afirmacions o objeccions principals, prepara respostes segons **Reconèixer → Replantejar → Demostrar**.\n\n## Preguntes de descoberta\nProposa 3–5 preguntes obertes que revelin amb naturalitat al comprador limitacions en seguretat, TCO, dependència o desplegament.\n\n## Proves i verificacions\nUtilitza només casos o comparatives comprovats. Marca afirmacions no verificades amb «[CAL VERIFICAR: …]» i evita rumors despectius."
  },
  "kpi-anomaly-analysis": {
    "name": "Anàlisi d’anomalies de KPI i mètriques",
    "description": "Per diagnosticar caigudes de KPI, pics, anomalies de conversió, desviacions d’ingressos o fluctuacions del tauler.",
    "outcomeSummary": "Primer qualitat de dades, després segments, embut, factors externs i estacionals, hipòtesis prioritzades i consultes de verificació.",
    "examplePrompt": "@Anàlisi d’anomalies de KPI i mètriques esbrina per què l’activació setmanal va caure un 18 % dimarts",
    "instructions": "Investiga la pujada o baixada de manera sistemàtica, sense precipitar conclusions.\n\n## 1. Definir l’anomalia i comprovar primer les dades\nIndica definició exacta, referència, canvi observat, magnitud i hora. Abans d’assumir un canvi real, comprova fallades de seguiment, retards d’ETL o canalització, canvis d’esquema o definició, trànsit de bots i variacions del denominador.\n\n## 2. Segments i embut\nDesglossa la diferència pels talls més reveladors (canal d’adquisició, regió, plataforma o dispositiu, nivell de client, cohort i etapa de l’embut) per saber si és general o local.\n\n## 3. Versions internes i factors externs o estacionals\nContrasta desplegaments, canvis de preus o campanyes, cicles de facturació, festius i efectes del dia de la setmana.\n\n## 4. Hipòtesis prioritzades i verificació\nOrdena de 2 a 4 hipòtesis per probabilitat i impacte. Especifica per a cadascuna la consulta SQL, comprovació al tauler o cerca als registres que la confirmi o descarti i qui actuarà de seguida. Separa fets confirmats d’hipòtesis obertes."
  }
} satisfies SkillTemplatePack;
