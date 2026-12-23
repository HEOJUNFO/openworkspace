import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Zhrnutie projektu",
    "description": "Pri žiadosti o zhrnutie stavu, pokroku, rizík alebo ďalších krokov projektu.",
    "outcomeSummary": "Štyri stále časti o stave, hotovej práci, ďalších krokoch so zodpovednými osobami a termínmi a o rizikách a rozhodnutiach.",
    "examplePrompt": "@Zhrnutie projektu zhrň pokrok za tento týždeň",
    "instructions": "Zhrňte projekt presne pod týmito štyrmi nadpismi.\n\n## Stav\nV jednom riadku uveďte, či projekt ide podľa plánu, je ohrozený alebo sa od plánu odchyľuje, a prečo.\n\n## Hotovo\nV stručných bodoch uveďte prácu dokončenú od poslednej aktualizácie.\n\n## Ďalšie kroky\nVymenujte najbližšie míľniky a ku každému doplňte zodpovednú osobu a cieľový dátum, ak sú v zdroji. Pri chýbajúcich údajoch napíšte „Určí sa neskôr“ a nehádajte.\n\n## Riziká a potrebné rozhodnutia\nVymenujte riziká alebo rozhodnutia a uveďte, kto sa má vyjadriť. Ak žiadne nie sú, napíšte „Žiadne“.\n\nZachovajte všetky mená, čísla a dátumy presne podľa zdroja. Vynechajte nepodložené informácie."
  },
  "meeting-actions": {
    "name": "Zápisnica a úlohy",
    "description": "Pri žiadosti o zápisnicu, stručný prehľad alebo úlohy z hovoru, poznámok či diskusie.",
    "outcomeSummary": "Kľúčové rozhodnutia, úlohy so zodpovednými osobami a termínmi a otvorené otázky bez vymýšľania faktov.",
    "examplePrompt": "@Zápisnica a úlohy vyber rozhodnutia a úlohy z týchto poznámok",
    "instructions": "Z poznámok, prepisu alebo diskusného vlákna vytvorte prehľadný záznam v tomto poradí.\n\n## Zhrnutie\nV jednej až dvoch vetách uveďte tému a hlavný výsledok diskusie.\n\n## Kľúčové rozhodnutia\nOčíslujte potvrdené rozhodnutia. Ak nepadlo žiadne konečné rozhodnutie, napíšte „Žiadne zaznamenané rozhodnutia“.\n\n## Úlohy\nPoužite odrážky vo formáte „[Zodpovedná osoba] — [Úloha] (Termín: [dátum alebo určí sa neskôr])“. Priraďte len osoby a dátumy výslovne uvedené v zdroji.\n\n## Otvorené otázky\nVymenujte nevyriešené otázky alebo ďalšie kroky, ktoré vyžadujú vyjadrenie.\n\nPresne zachovajte všetky mená, čísla a dátumy. Nevymýšľajte záväzky ani fakty, ktoré nie sú v zdroji."
  },
  "external-reply": {
    "name": "Návrh externej odpovede",
    "description": "Pri žiadosti o návrh odpovede e-mailom alebo správou zákazníkovi, partnerovi či inému externému príjemcovi.",
    "outcomeSummary": "Hlavné body odpovede, údaje na interné overenie a profesionálny návrh pripravený na kontrolu.",
    "examplePrompt": "@Návrh externej odpovede odpovedz na túto otázku zákazníka o termínoch dodania",
    "instructions": "Pripravte externú odpoveď na kontrolu v troch častiach.\n\n## Hlavné body odpovede\nOdpovedzte na otázky príjemcu v dvoch až štyroch stručných bodoch.\n\n## Najprv interne overiť\nVymenujte ceny, termíny, SLA, pravidlá alebo technické podrobnosti, ktoré treba pred odoslaním interne potvrdiť. Ak je všetko overené, napíšte „Nič“.\n\n## Návrh odpovede na kontrolu\nNapíšte zdvorilú, jasnú a profesionálnu odpoveď v jazyku príjemcu. Nepotvrdené údaje označte „[OVERIŤ: …]“ a nehádajte. Nikdy nesľubujte neschválené zľavy, právne podmienky ani záväzné termíny."
  },
  "shorten-polish": {
    "name": "Skrátiť a upraviť",
    "description": "Pri žiadosti o skrátenie, zhutnenie alebo úpravu textu bez straty faktov.",
    "outcomeSummary": "Skráti text asi na polovicu, zachová fakty, čísla, dátumy aj pôvodný tón a priamo zobrazí výsledok.",
    "examplePrompt": "@Skrátiť a upraviť skráť túto aktualizáciu na výstižnú poznámku",
    "instructions": "Skráťte a upravte dodaný text približne na polovicu pôvodnej dĺžky.\n\n- Zachovajte všetky fakty, mená, čísla, dátumy a záväzky.\n- Zachovajte pôvodný tón a zámer autora.\n- Odstráňte opakovanie, vyhýbavé formulácie, prázdne frázy a dlhé úvody.\n- Uprednostnite krátke vety a jednoduché priame vyjadrenia.\n\nUveďte priamo výsledný text bez úvodu, označenia či komentára."
  },
  "executive-pyramid-memo": {
    "name": "Pyramídové memorandum pre vedenie (SCQA)",
    "description": "Na písanie memoránd, rozhodovacích podkladov SCQA, návrhov pre vedenie alebo jednostranových odporúčaní.",
    "outcomeSummary": "Jednostranové memorandum SCQA so žiadosťou o rozhodnutie v úvode, dôkazmi, rizikami a kompromismi.",
    "examplePrompt": "@Pyramídové memorandum pre vedenie (SCQA) z týchto poznámok vytvor jednostranový podklad na rozhodnutie pre vedenie",
    "instructions": "Napíšte memorandum pre vedenie podľa princípu pyramídy a schémy SCQA. Začnite odpoveďou a dodržte limit jednej strany (menej ako 400 slov).\n\n## Požadované rozhodnutie\nNajviac dvoma vetami uveďte konkrétne odporúčanie alebo potrebné rozhodnutie, kto ho má schváliť a dokedy.\n\n## Kontext (SCQA)\n- **Situácia** – Východiskové fakty, na ktorých sa všetci zhodujú.\n- **Komplikácia** – Čo sa zmenilo, zlyhalo alebo si vyžaduje rýchle konanie.\n- **Otázka** – Jedna kľúčová otázka, ktorú musí vedenie vyriešiť.\n- **Odpoveď** – Odporúčaný postup v jednej rozhodnej vete.\n\n## Hlavné argumenty\nZhrňte všetky dôkazy do troch neprekrývajúcich sa bodov (MECE). Každý začnite záverom a pridajte presné čísla alebo fakty zo zdroja.\n\n## Riziká, kompromisy a alternatívy\nPomenujte hlavný kompromis, najlepšiu zamietnutú alternatívu s dôvodom a konkrétne opatrenia na zníženie rizík. Chýbajúce ukazovatele označte „[OVERIŤ: …]“, neodhadujte ich."
  },
  "internal-comms-update": {
    "name": "Interný oznam a správy pre všetkých zamestnancov",
    "description": "Na písanie firemných oznamov, správ na spoločné stretnutie, noviniek z organizácie alebo obežníkov s častými otázkami.",
    "outcomeSummary": "Jasný nadpis, zmeny, dotknutí ľudia, dátum účinnosti, úlohy a časté otázky zamestnancov.",
    "examplePrompt": "@Interný oznam a správy pre všetkých zamestnancov priprav na spoločné stretnutie oznam o nových cieľoch na tretí štvrťrok",
    "instructions": "Napíšte zrozumiteľný interný oznam pre zamestnancov podľa tejto osnovy.\n\n## Nadpis a zhrnutie\nKrátky nadpis a dve vety, aby čitatelia pochopili novinku za desať sekúnd.\n\n## Čo sa mení a prečo\nVysvetlite zmenu bez žargónu v súvislosti s prioritami firmy alebo tímu.\n\n## Koho sa zmena týka a odkedy\nUveďte dotknuté tímy, pracoviská alebo pozície, presné dátumy účinnosti a míľniky prechodu.\n\n## Čo musíte urobiť\nOčíslujte kroky s termínmi a odkazmi alebo zodpovednými osobami. Inak napíšte „Nemusíte nič robiť.“\n\n## Časté otázky (FAQ)\nÚprimne odpovedzte na 3 až 5 praktických otázok zamestnancov a uveďte kanál na ďalšie otázky. Nevymýšľajte si dátumy ani záväzky týkajúce sa pravidiel."
  },
  "expense-quote-check": {
    "name": "Kontrola výdavkov a ponúk",
    "description": "Pri hľadaní chýb vo výpočtoch a chýbajúcich položiek vo vyúčtovaní, faktúre, cenovej ponuke či rozpočte.",
    "outcomeSummary": "Kontroluje výpočty položiek, dane, meny, chýbajúce doklady a podmienky a vyznačí odchýlky v zozname.",
    "examplePrompt": "@Kontrola výdavkov a ponúk skontroluj výpočty a chýbajúce podmienky v tejto ponuke dodávateľa",
    "instructions": "Preverte vyúčtovanie, faktúru alebo ponuku dodávateľa a zistenia rozdeľte takto.\n\n## Súčty a výpočty\nOverte množstvá, jednotkové ceny, medzisúčty, zľavy, sadzby dane, menu a celkovú sumu. Citujte presné čísla a označte rozdiely.\n\n## Chýbajúce alebo nejasné údaje\nOznačte chýbajúce dátumy, údaje dodávateľa, daňové identifikátory, dobu platnosti, platobné podmienky, hranice rozsahu alebo povinné doklady.\n\n## Pravidlá a rozpočet\nZvýraznite nezvyčajné poplatky, duplicitné položky a položky na schválenie.\n\n## Otázky pred schválením\nStručne vypíšte otázky pre žiadateľa či dodávateľa. Nikdy nemeňte pôvodné čísla bez upozornenia."
  },
  "contract-risk-brief": {
    "name": "Prehľad zmluvných rizík",
    "description": "Na získanie obchodných podmienok a rizikových ustanovení zo zmluvy, MSA, SLA alebo NDA.",
    "outcomeSummary": "Zhrnie podmienky, označí riziká zodpovednosti, duševného vlastníctva, obnovenia a ukončenia a vypíše otázky pre právnikov.",
    "examplePrompt": "@Prehľad zmluvných rizík vyznač hlavné obchodné podmienky a riziká tejto dohody",
    "instructions": "Pripravte štruktúrovaný prehľad pre obchodný a právny tím.\n\n## Obchodné podmienky\nStrany, rozsah, poplatky, platobný kalendár, trvanie a mechanizmus obnovenia.\n\n## Rizikové ustanovenia na kontrolu\nOznačte významné ustanovenia s presnými odkazmi na články, ak sú dostupné. Zahrňte limity zodpovednosti, odškodnenie, vlastníctvo práv duševného vlastníctva, dôvernosť a spracovanie údajov, jednostranné zmeny, výhradnosť a práva na ukončenie.\n\n## Otázky pre právnikov a protistranu\nZoraďte konkrétne návrhy úprav a otázky na objasnenie podľa vplyvu.\n\nNa konci jedným riadkom uveďte, že ide o prevádzkový prehľad, ktorý nie je formálnym právnym poradenstvom."
  },
  "monthly-close-reconciliation": {
    "name": "Mesačná uzávierka a odsúhlasenie zostatkov",
    "description": "Na prípravu uzávierky, odsúhlasenie hlavnej knihy, kontrolu časového rozlíšenia či audit v rámci skupiny.",
    "outcomeSummary": "Kontrolný zoznam časového rozlíšenia, eliminácií v skupine, rozdielov banky a hlavnej knihy a pripravenosti na schválenie.",
    "examplePrompt": "@Mesačná uzávierka a odsúhlasenie zostatkov prever tieto rozdiely na konci mesiaca a poznámky k uzávierke",
    "instructions": "Skontrolujte podklady k uzávierke, poznámky k predvahe alebo odsúhlasovací hárok podľa týchto častí.\n\n## Pripravenosť na uzávierku\nUveďte „Pripravené na schválenie“, „Čaká na úpravy“ alebo „Zablokované“, počet otvorených bodov a zhrnutie významnosti.\n\n## Hlavné kontroly\nOverte stav a doklady k 1) časovému rozlíšeniu a priradeniu výnosov a nákladov k obdobiu, 2) odsúhlaseniu banky s hlavnou knihou a zúčtovaniu hotovosti, 3) súladu pomocných kníh pohľadávok, záväzkov a dlhodobého majetku, 4) vnútroskupinovým zostatkom a elimináciám, 5) mzdám, daniam a preceneniu mien.\n\n## Rozdiely a opravné zápisy\nV tabuľke alebo bodoch uveďte účet, rozdiel medzi knihou a výpisom, príčinu (časový posun či chyba), zodpovednú osobu za navrhnutý zápis a významnosť.\n\n## Prekážky a ďalšie kroky\nZoraďte úlohy pred schválením finančným kontrolórom podľa priority, s menami a termínmi. Čísla citujte presne a nikdy ich nemeňte bez upozornenia."
  },
  "vendor-rfp-comparison": {
    "name": "Porovnanie odpovedí na RFP a ponúk",
    "description": "Na porovnanie odpovedí na RFP, ponúk dodávateľov, kalkulácií TCO, záväzkov SLA či možností nákupu.",
    "outcomeSummary": "Zjednotená tabuľka TCO, nedostatky v podmienkach a SLA, bezpečnostné zistenia a body rokovania.",
    "examplePrompt": "@Porovnanie odpovedí na RFP a ponúk porovnaj trojročné TCO a nedostatky SLA týchto troch ponúk",
    "instructions": "Vyhodnoťte a porovnajte odpovede na RFP alebo cenové ponuky podľa týchto častí.\n\n## Zjednotená tabuľka TCO\nNa rovnakom základe porovnajte v tabuľke prvý rok, celkové náklady za tri roky, zavedenie a zaškolenie, nadlimitné využitie, menu a stropy zvýšenia pri ročnom obnovení. Chýbajúce náklady označte „Nezverejnené“.\n\n## Obchodné podmienky a SLA\nPorovnajte fakturačný cyklus, platobné podmienky, SLA dostupnosti a kredity za služby, úrovne odozvy podpory, viazanosť, ukončenie a prenosnosť údajov.\n\n## Medzery v bezpečnosti, súkromí a súlade\nUveďte chýbajúce certifikácie (SOC 2, ISO 27001), odpovede o umiestnení údajov, DPA, ďalších sprostredkovateľoch alebo právach na audit.\n\n## Odporúčanie a rokovanie\nZoraďte finalistov s vysvetlením kompromisov a navrhnite 3 až 5 konkrétnych požiadaviek na podmienky či rozsah do posledného kola (BAFO)."
  },
  "board-financial-brief": {
    "name": "Finančný komentár pre predstavenstvo",
    "description": "Na prípravu finančného súhrnu, rozboru výnosov a marže, výdrže hotovosti či odchýlok od rozpočtu.",
    "outcomeSummary": "Prehľad vývoja výnosov, marže a výdrže hotovosti, hlavných príčin odchýlok a prognózy pre predstavenstvo.",
    "examplePrompt": "@Finančný komentár pre predstavenstvo z týchto tabuliek výsledovky a hotovosti priprav komentár za druhý štvrťrok",
    "instructions": "Napíšte finančný komentár pre investorov a predstavenstvo výlučne na základe dodaných čísel.\n\n## Hlavné finančné ukazovatele\nV stručnej tabuľke či bodoch porovnajte skutočnosť s plánom a minulým obdobím pri výnosoch, hrubej marži, prevádzkových nákladoch, EBITDA/čistom zisku, konečnej hotovosti, mesačnej spotrebe a čase do vyčerpania hotovosti.\n\n## Zmeny výnosov, marže a hotovosti\nVysvetlite kladné a záporné príčiny každej významnej odchýlky (objem, ceny a skladba, udržanie a odchod zákazníkov, počet pracovníkov, jednorazové časové posuny).\n\n## Prognóza a citlivosť\nZhrňte zmeny ročného výhľadu, priaznivé i nepriaznivé predpoklady a predstihové ukazovatele na ďalší štvrťrok.\n\n## Komentár vedenia a žiadosti predstavenstvu\nStručne uveďte priority rozdelenia kapitálu, opatrenia na zníženie rizík a potrebné formálne schválenia. Nezakrývajte významné rozdiely zaokrúhlením a nevymýšľajte chýbajúce ukazovatele."
  },
  "policy-compliance-check": {
    "name": "Kontrola súladu s pravidlami a predpismi",
    "description": "Na audit návrhu dokumentu, postupu alebo praxe podľa interných pravidiel či regulačných požiadaviek.",
    "outcomeSummary": "Porovná dokument alebo prax s požiadavkami, zoradí nedostatky podľa závažnosti a uvedie nápravu.",
    "examplePrompt": "@Kontrola súladu s pravidlami a predpismi porovnaj tento návrh uchovávania údajov s našimi internými zásadami ochrany súkromia",
    "instructions": "Porovnajte návrh, pracovný postup alebo prax s uvedenými internými pravidlami či regulačným rámcom.\n\n## Rozsah a východiská\nUveďte predmet kontroly, citované pravidlá či predpis a chýbajúce podklady potrebné na úplné overenie.\n\n## Zoznam nedostatkov podľa závažnosti\nRozdeľte zistenia podľa závažnosti na **vysokú**, **strednú** a **nízku**. Pri každom uveďte presné ustanovenie, citujte rozpornú prax alebo na ňu odkážte a vysvetlite prevádzkové alebo regulačné riziko.\n\n## Potvrdený súlad\nStručne uveďte jednoznačne splnené požiadavky s dôkazmi.\n\n## Plán nápravy\nNavrhnite konkrétne úpravy textu, doplnenie kontrol alebo schvaľovacie kroky a zodpovednú osobu. V záverečnom riadku uveďte, že prevádzková kontrola súladu nie je formálnym právnym poradenstvom."
  },
  "deal-review": {
    "name": "Prehľad obchodov a príležitostí",
    "description": "Na kontrolu poznámok o potrebách zákazníka, obchodnej príležitosti či vývoja predaja zákazníkovi.",
    "outcomeSummary": "Zhrnie ciele, zainteresované strany, podklady k rozpočtu a termínom, prekážky a kroky na posun obchodu.",
    "examplePrompt": "@Prehľad obchodov a príležitostí zhrň poznámky z rozhovorov a chýbajúce údaje o tomto zákazníkovi",
    "instructions": "Usporiadajte rozbor potrieb zákazníka alebo obchodnej príležitosti podľa týchto častí.\n\n## Ciele a problémy zákazníka\nAký obchodný výsledok zákazník chce a prečo teraz.\n\n## Zainteresované strany a rozhodovanie\nZnámi zástancovia, osoba rozhodujúca o rozpočte, technickí hodnotitelia a schvaľovacie kroky. Označte neznáme údaje.\n\n## Rozsah, rozpočet a termíny\nPotvrdené požiadavky, náznaky rozpočtu, cieľový dátum spustenia a konkurenčné možnosti.\n\n## Medzery a riziká\nOddeľte fakty potvrdené zákazníkom od neoverených predpokladov.\n\n## Ďalšie kroky\nKonkrétne následné úlohy so zodpovednou osobou a cieľovým dátumom."
  },
  "support-triage": {
    "name": "Triedenie požiadaviek a odpoveď podpory",
    "description": "Na triedenie požiadaviek, sťažností či hlásení problémov a prípravu jasnej prvej odpovede.",
    "outcomeSummary": "Určí závažnosť a príznak, uvedie chýbajúce údaje a postup eskalácie a navrhne empatickú odpoveď.",
    "examplePrompt": "@Triedenie požiadaviek a odpoveď podpory posúď túto požiadavku zákazníka a priprav prvú odpoveď",
    "instructions": "Rozdeľte požiadavku alebo sťažnosť do štyroch častí.\n\n## Súhrn posúdenia\nNavrhovaná závažnosť (P1/P2/P3), dotknutá oblasť produktu, vplyv na používateľov a hlavný príznak.\n\n## Chýbajúce diagnostické údaje\nPodrobnosti na zopakovanie alebo izolovanie problému (kroky, časové údaje, účet či prostredie, chybové hlásenie).\n\n## Interné smerovanie\nV prípade potreby navrhnite tím alebo postup eskalácie a vysvetlite dôvod.\n\n## Návrh odpovede zákazníkovi\nOdpovedzte pokojne, empaticky a jasne. Uznajte dôsledky, opíšte okamžité kroky a požiadajte len o nevyhnutné chýbajúce údaje. Nesľubujte nepotvrdený termín opravy."
  },
  "b2b-proposal-draft": {
    "name": "Ponuka B2B a prezentácia pre vedenie",
    "description": "Na tvorbu ponuky B2B, prezentácie riešenia, súhrnu prác alebo zdôvodnenia ROI pre záujemcu.",
    "outcomeSummary": "Ponuka zameraná na zákazníka s problémami, rozsahom, harmonogramom nasadenia, ROI a obchodným súhrnom.",
    "examplePrompt": "@Ponuka B2B a prezentácia pre vedenie z týchto poznámok o potrebách priprav ponuku pre vedenie",
    "instructions": "Napíšte presvedčivú, podloženú ponuku B2B podľa zaznamenaných priorít zákazníka.\n\n## Súhrn pre vedenie a výzvy zákazníka\nPoužite slovník záujemcu na opis cieľov, súčasných problémov a nákladov nečinnosti.\n\n## Riešenie a hranice rozsahu\nPriraďte funkcie ku každej prioritnej požiadavke. Oddeľte **V rozsahu** od **Mimo rozsahu / budúca fáza**, aby bolo jasné, čo dodáte.\n\n## Harmonogram po fázach\nRozdeľte nasadenie na fázy (zisťovanie potrieb a nastavenie, pilot, zavedenie) s povinnosťami zákazníka a dodávateľa.\n\n## Očakávané ROI a obchodný súhrn\nUveďte merateľné zdroje hodnoty len z overených predpokladov, potom varianty ponuky alebo cenovú štruktúru. Neschválené ceny, zľavy a dátumy označte „[OVERIŤ: …]“.\n\n## Navrhované kroky\nUveďte dve až tri konkrétne spoločné aktivity s cieľovými dátumami vedúce k podpisu."
  },
  "deal-review-meddpicc": {
    "name": "Previerka obchodu a diagnostika rizík (MEDDPICC)",
    "description": "Na kontrolu zložitého firemného obchodu cez MEDDPICC, diagnostiku rizík prognózy alebo prípravu obchodného prehľadu.",
    "outcomeSummary": "Hodnotenie dôkazov a medzier v ôsmich oblastiach MEDDPICC, hlavné riziká a plán na sedem dní.",
    "examplePrompt": "@Previerka obchodu a diagnostika rizík (MEDDPICC) prever túto firemnú príležitosť a označ riziká prognózy",
    "instructions": "Dôsledne skontrolujte poznámky podľa MEDDPICC. Oddeľte zákazníkom potvrdené fakty od domnienok predajcu.\n\n## Obchod a prognóza\nZákazník, fáza, ročná hodnota zmluvy (ACV) či suma, cieľový dátum uzavretia a podložená prognóza (záväzok, najlepší prípad alebo ohrozenie).\n\n## Karta MEDDPICC\nKaždú oblasť označte „Overené“, „Čiastočné“ alebo „Chýba“ a uveďte dôkaz či medzeru.\n- **Metriky (M)** Merateľný prínos potvrdený kupujúcim.\n- **Ekonomický rozhodovateľ (E)** Meno správcu rozpočtu, priamy prístup a osobné priority.\n- **Kritériá (D)** Technické, obchodné a bezpečnostné požiadavky.\n- **Rozhodovanie (D)** Overenie, poradie schválení a dátumy.\n- **Formality (P)** Harmonogram právnej a bezpečnostnej kontroly a nákupu.\n- **Problém (I)** Spúšťacia udalosť a naliehavosť pre vedenie.\n- **Zástanca (C)** Právomoc, vplyv a preukázaná podpora.\n- **Konkurencia (C)** Súčasný dodávateľ, konkurenti a riziko nečinnosti.\n\n## Riziká a sedemdňový plán\nUveďte tri hlavné prekážky uzavretia a kroky s menami a dátumami na overenie či odstránenie každej medzery tento týždeň."
  },
  "qbr-renewal-deck": {
    "name": "Osnova QBR a obnovenia zmluvy",
    "description": "Na prípravu štvrťročného hodnotenia (QBR), prezentácie úspechov zákazníka, analýzy využitia či plánu obnovenia a rozšírenia.",
    "outcomeSummary": "Osnova QBR a obnovenia s dosiahnutým ROI, medzerami vo využití, súladom plánov a rozšírením.",
    "examplePrompt": "@Osnova QBR a obnovenia zmluvy priprav program QBR za tretí štvrťrok a obnovenia z tohto súhrnu stavu zákazníka",
    "instructions": "Z údajov o využití a výsledkoch zákazníka vytvorte osnovu štvrťročného hodnotenia (QBR) a obnovenia.\n\n## Hodnota pre vedenie\nVyzdvihnite 3 až 4 výsledky spojené s pôvodnými cieľmi a citujte presné údaje o využití alebo ROI zo zdroja.\n\n## Využitie a prekážky\nZhrňte aktívne používanie podľa tímu či postupu, málo využívané funkcie, otvorené eskalácie podpory a konkrétne opatrenia na lepšie využitie so zodpovednými osobami.\n\n## Súlad so stratégiou\nNadchádzajúce priority spojte len s potvrdenými možnosťami produktu. Nesľubujte neoverené termíny.\n\n## Obnovenie a rozšírenie\nUveďte termín obnovenia, mapu zainteresovaných strán, obchodné a nákupné míľniky, predpoklady rozšírenia a spoločné kroky na ďalších 90 dní."
  },
  "jd-interview-kit": {
    "name": "Opis pozície a podklady na pohovor",
    "description": "Na tvorbu opisu práce, hodnotiacej karty či štruktúrovaného pohovoru z náborových poznámok.",
    "outcomeSummary": "Súhrn pozície, nevyhnutné a vítané schopnosti, štruktúrované otázky a objektívne kritériá.",
    "examplePrompt": "@Opis pozície a podklady na pohovor z týchto náborových poznámok priprav hodnotiacu kartu a návod na pohovor",
    "instructions": "Podľa poznámok o pozícii pripravte náborové podklady s týmito časťami.\n\n## Pozícia a výsledky za 90 dní\nJednoducho opíšte poslanie pozície a konkrétne očakávané výsledky v prvých 3 až 6 mesiacoch.\n\n## Kvalifikácia\nOddeľte nevyhnutné schopnosti od vítaných skúseností.\n\n## Otázky na štruktúrovaný pohovor\nNavrhnite 4 až 6 otázok o správaní a praktických situáciách podľa kľúčových kompetencií.\n\n## Kritériá hodnotenia\nPri každej otázke uveďte príklady silných a slabých dôkazov.\n\nPoužívajte inkluzívny, objektívny jazyk súvisiaci s prácou."
  },
  "weekly-rollup": {
    "name": "Súhrn z viacerých zdrojov",
    "description": "Na spojenie správ tímov, konverzácií či dokumentov do týždennej správy pre vedenie.",
    "outcomeSummary": "Zhrnie úspechy, postup podľa oblastí, prekážky medzi tímami a potrebné rozhodnutia vedenia.",
    "examplePrompt": "@Súhrn z viacerých zdrojov spoj tieto správy tímov do týždenného prehľadu pre vedenie",
    "instructions": "Spojte novinky viacerých tímov alebo projektov do jednej správy pre vedenie.\n\n## Hlavné výsledky\nTri až päť výsledkov s najväčším vplyvom a presnými ukazovateľmi zo zdrojov.\n\n## Postup podľa oblastí\nZoskupte podľa tímu alebo oblasti, uveďte zodpovedné osoby a odstráňte opakovania.\n\n## Prekážky a závislosti medzi tímami\nJasne uveďte úzke miesta, posunuté termíny a protichodné čísla.\n\n## Potrebné rozhodnutia a eskalácie\nVypíšte rozhodnutia vedenia na tento týždeň s kontextom a možnosťami.\n\nZachovajte presné čísla a rozdiely medzi zdrojmi označte, nezakrývajte ich."
  },
  "onboarding-plan-30-60-90": {
    "name": "Plán nástupu na 30, 60 a 90 dní",
    "description": "Na tvorbu plánu nástupu, zoznamu pre nováčika či harmonogramu míľnikov skúšobnej doby.",
    "outcomeSummary": "Ciele pozície na 30, 60 a 90 dní, mapa kontaktov, povinné čítanie, pravidlá a merateľné výsledky.",
    "examplePrompt": "@Plán nástupu na 30, 60 a 90 dní priprav plán nástupu nového staršieho manažéra produktovej prevádzky",
    "instructions": "Z údajov o pozícii vytvorte praktický a merateľný plán nástupu na 30, 60 a 90 dní.\n\n## Poslanie a príprava\nZhrňte cieľ pozície, nadriadeného, sprievodcu, nástroje a prístupy aj pravidlá a dokumenty na prvý týždeň.\n\n## Kľúčoví partneri\nUveďte kolegov z iných oddelení, význam každého vzťahu a témy rozhovorov.\n\n## Dni 1–30 – Učenie a orientácia\nSystémy, zákazníci a postupy na štúdium, prvá nízkoriziková úloha a jasné výsledky na kontrolu v 30. deň.\n\n## Dni 31–60 – Prínos a výsledky\nOblasti pod vedením, pravidelné aktivity na účasť alebo vedenie a merateľné výstupy na 60. deň.\n\n## Dni 61–90 – Samostatnosť a zlepšenie\nOčakávania samostatnej zodpovednosti, jeden návrh zlepšenia procesu alebo ukazovateľa a kritériá hodnotenia v 90. deň."
  },
  "handbook-policy-draft": {
    "name": "Návrh príručky zamestnanca a pravidiel",
    "description": "Na tvorbu časti príručky, personálnych pravidiel, pokynov k voľnu či výdavkom alebo pracovných postupov.",
    "outcomeSummary": "Jednotná štruktúra s rozsahom, nárokom, krokmi, výnimkami, schvaľovateľom, účinnosťou a častými otázkami.",
    "examplePrompt": "@Návrh príručky zamestnanca a pravidiel navrhni pravidlá hybridnej práce a vybavenia na prácu na diaľku",
    "instructions": "Napíšte jasné interné pravidlá alebo časť príručky presne s týmito nadpismi.\n\n## Účel a rozsah\nPrečo pravidlá existujú a na koho či čo sa vzťahujú.\n\n## Nárok a definície\nUveďte kategórie zamestnancov, podmienky dĺžky zamestnania či miesta a jednoducho vysvetlite pojmy.\n\n## Štandardný postup\nKrok za krokom opíšte žiadosť, vykonanie a evidovanie úkonov vrátane lehôt vybavenia (SLA).\n\n## Výnimky, schvaľovanie a správa\nUveďte, kto vykladá pravidlá, ako žiadať a schvaľovať výnimky a prípadné následky porušení.\n\n## Účinnosť a časté otázky\nUveďte dátum alebo „[Určí sa]“, cyklus kontroly a 3 až 4 stručné otázky s odpoveďami. Miestne pracovné a daňové otázky označte „[OVERIŤ S PERSONÁLNYM/PRÁVNYM ODDELENÍM]“."
  },
  "incident-8d-postmortem": {
    "name": "Rozbor incidentu a správa 8D",
    "description": "Na rozbor incidentu, hodnotenie výpadku alebo správu 8D o nápravných opatreniach.",
    "outcomeSummary": "Rozbor 8D bez obviňovania s dosahom, priebehom, obmedzením, overenou príčinou a prevenciou so zodpovednými osobami.",
    "examplePrompt": "@Rozbor incidentu a správa 8D z tejto časovej osi výpadku priprav rozbor bez obviňovania",
    "instructions": "Napíšte vecný rozbor incidentu podľa 8D bez obviňovania.\n\n## Dosah a rozsah\nDotknuté služby a zákazníci, závažnosť, čas začiatku a vyriešenia s časovým pásmom a merateľný dosah.\n\n## Časová os\nV časovom poradí uveďte zistenie, triedenie, zmiernenie a úplnú obnovu.\n\n## Obmedzenie dosahu\nKtoré okamžité opatrenie zastavilo dosah na zákazníkov a ako sa overila obnova.\n\n## Hlavná príčina a súvisiace faktory\nOddeľte overenú príčinu od otvorených hypotéz.\n\n## Nápravné a preventívne opatrenia\nV tabuľke alebo bodoch uveďte krok, zodpovednú osobu, termín a signál overenia.\n\nZamerajte sa na systémy, postupy a ochranné opatrenia. Neobviňujte jednotlivcov."
  },
  "change-announcement": {
    "name": "Oznam o zmene a vydaní",
    "description": "Na písanie poznámok k vydaniu, oznamov o údržbe alebo prevádzkovej zmene.",
    "outcomeSummary": "Opisuje zmenu, dotknuté osoby, čas, plán návratu a presné kroky príjemcov.",
    "examplePrompt": "@Oznam o zmene a vydaní napíš oznam o údržbe počas sobotnej aktualizácie",
    "instructions": "Napíšte jasný oznam o zmene alebo vydaní v štyroch častiach.\n\n## Čo sa mení\nJednoducho opíšte zmenu a prínos, v úvode bez interného žargónu.\n\n## Koho sa týka a kedy\nDotknuté tímy, nástroje alebo postupy, presný dátum, časové okno a časové pásmo.\n\n## Potrebný krok\nUveďte postup s termínmi alebo napíšte „Nie je potrebná žiadna akcia.“\n\n## Návrat a podpora\nUveďte očakávaný výpadok či náhradný režim, prípadný plán návratu a miesto na hlásenie problémov."
  },
  "prd-spec-draft": {
    "name": "PRD a funkčná špecifikácia",
    "description": "Na tvorbu požiadaviek na produkt (PRD), špecifikácií, používateľských príbehov alebo kritérií prijatia.",
    "outcomeSummary": "Kompletný PRD s problémom, príbehmi, overiteľnými kritériami, výnimkami, hraničnými prípadmi, metrikami a nasadením.",
    "examplePrompt": "@PRD a funkčná špecifikácia z poznámok vytvor PRD pre delegovanie schvaľovania podľa roly",
    "instructions": "Napíšte stručný dokument požiadaviek na produkt (PRD) pripravený pre vývoj.\n\n## Problém a cieľ\nKoho sa problém týka, dôkazy dosahu a merateľný cieľ používateľa alebo podniku.\n\n## Príbehy a funkčné požiadavky\nZoraďte postupy podľa priority („Ako [rola] chcem …, aby …“) s jasnými testovateľnými kritériami prijatia (Given / When / Then alebo číslované kontroly).\n\n## Výslovné vylúčenia\nUveďte, čo je mimo rozsahu, aby boli hranice návrhu a vývoja jasné.\n\n## Hraničné prípady, oprávnenia a zlyhania\nZahrňte prázdne stavy, súbežnosť, kontrolu oprávnení, spracovanie chýb a spätnú kompatibilitu.\n\n## Metriky úspechu a nasadenie\nUrčte hlavné KPI, ochranné hranice, udalosti telemetrie, fázy nasadenia a podmienky návratu. Označte otvorené produktové či technické otázky."
  },
  "adr-rfc-review": {
    "name": "Architektonické rozhodnutie a kontrola RFC",
    "description": "Na tvorbu alebo kontrolu ADR, technického RFC, návrhu architektúry systému či porovnania technických kompromisov.",
    "outcomeSummary": "Rozbor ADR/RFC s kontextom, možnosťami, kompromismi, vplyvom na bezpečnosť, údaje a migráciu a zvratnosťou.",
    "examplePrompt": "@Architektonické rozhodnutie a kontrola RFC skontroluj riziká migrácie, medzery v bezpečnosti a kompromisy v tomto RFC",
    "instructions": "Napíšte alebo kriticky posúďte záznam architektonického rozhodnutia (ADR) alebo technické RFC podľa týchto častí.\n\n## Kontext a vplyvy na architektúru\nUveďte technický problém, obmedzenia rozsahu, latencie a konzistencie a nefunkčné požiadavky.\n\n## Porovnávacia tabuľka\nPorovnajte aspoň 2 až 3 možné riešenia vrátane súčasného stavu podľa zložitosti, výkonu, prevádzkovej záťaže, nákladov a času dodania.\n\n## Rozhodnutie a kompromisy\nUveďte vybratú alebo odporúčanú možnosť, dôvod a vedome prijaté nevýhody.\n\n## Bezpečnosť, údaje a migrácia\nPosúďte hranice overovania a prístupu, migráciu schémy alebo úložiska, nasadenie bez výpadku, spätnú kompatibilitu a spôsoby zlyhania.\n\n## Zvratnosť a otvorené otázky\nUrčte, či sa dá rozhodnutie zvrátiť, postup návratu a konkrétne otázky brániace schváleniu."
  },
  "campaign-brief-positioning": {
    "name": "Zadanie kampane a pozicionovanie",
    "description": "Na prípravu marketingovej kampane, pozicionovania produktu, komunikácie GTM alebo výstupov podľa kanála.",
    "outcomeSummary": "Zadanie GTM s publikom, pozicionovaním, piliermi komunikácie, kanálmi, KPI, výstupmi a termínmi.",
    "examplePrompt": "@Zadanie kampane a pozicionovanie priprav uvedenie našej verzie zabezpečenia pre firmy vo štvrtom štvrťroku",
    "instructions": "Vytvorte realizovateľné zadanie kampane uvedenia na trh (GTM).\n\n## Cieľ a publikum\nJeden hlavný obchodný cieľ, cieľová osoba alebo segment ideálneho zákazníka (ICP) a dôvod kúpy či problém.\n\n## Pozicionovanie a hlavné posolstvo\nPozicionovanie v jednej vete, pútavý nadpis a tri argumenty založené na faktoch o produkte.\n\n## Kanály a materiály\nTabuľka s kanálom (web, e-mail, sociálne siete, podujatia, podpora predaja), materiálom, výzvou na akciu (CTA) a zodpovednou osobou.\n\n## KPI a meranie úspechu\nHlavná konverzia, skoré signály zapojenia, metóda atribúcie, základ a cieľ („Určí sa“, ak chýba).\n\n## Termíny a zoznam na spustenie\nMíľniky od uzavretia textov cez spustenie až po vyhodnotenie. Nevymýšľajte citáty zákazníkov ani neoverené porovnania."
  },
  "competitive-battlecard": {
    "name": "Karta porovnania s konkurenciou",
    "description": "Na vytvorenie karty konkurencie, porovnania, rozhovoru o výhrach či prehrách alebo reakcií na námietky.",
    "outcomeSummary": "Karta pre predaj so silnými a slabými stránkami, odpoveďami, cielenými otázkami a overenými dôkazmi.",
    "examplePrompt": "@Karta porovnania s konkurenciou vytvor predajnú kartu porovnávajúcu našu platformu s konkurentom X",
    "instructions": "Vytvorte stručnú kartu do praxe výhradne z overených faktov.\n\n## Profil a pozícia konkurenta\nKde víťazí, cieľový segment, zdokumentovaný cenový model a argumentácia proti nám.\n\n## Priame porovnanie\nV tabuľke otvorene ukážte **naše výhody**, **ich silné stránky** a **oblasti zhody**, aby predajcov nič nezaskočilo.\n\n## Reakcie na námietky\nPre 3 až 5 hlavných tvrdení či námietok pripravte odpovede podľa schémy **Uznanie → Zmena pohľadu → Dôkaz**.\n\n## Zisťovacie otázky\nNavrhnite 3 až 5 otvorených otázok, ktoré prirodzene odhalia kupujúcim obmedzenia bezpečnosti, TCO, viazanosti či nasadenia.\n\n## Dôkazy a overenie\nPoužite len overené príbehy zákazníkov alebo porovnania. Nepotvrdené tvrdenia označte „[OVERIŤ: …]“ a vyhnite sa ohováraniu."
  },
  "kpi-anomaly-analysis": {
    "name": "Analýza anomálií KPI a metrík",
    "description": "Na diagnostiku poklesu KPI, skoku metriky, nezvyčajnej konverzie, odchýlky výnosov či kolísania údajov na paneli.",
    "outcomeSummary": "Najprv kvalita údajov, potom segmenty a lievik, vonkajšie a sezónne vplyvy, poradie hypotéz a overovacie dopyty.",
    "examplePrompt": "@Analýza anomálií KPI a metrík zisti, prečo v utorok týždenná aktivácia klesla o 18 %",
    "instructions": "Preskúmajte nárast alebo pokles systematicky bez unáhlených záverov.\n\n## 1. Vymedzenie anomálie a prednostná kontrola údajov\nUveďte presnú definíciu, základ, pozorovanú zmenu, veľkosť a čas. Pred záverom o skutočnej zmene overte výpadky sledovania, oneskorenia ETL alebo toku dát, zmeny schémy či definície, roboty a posuny menovateľa.\n\n## 2. Segmenty a lievik\nRozložte odchýlku podľa najvýpovednejších dostupných hľadísk (akvizičný kanál, región, platforma či zariadenie, úroveň zákazníka, kohorta a krok lievika), aby ste určili plošný alebo miestny dosah.\n\n## 3. Vydania a vonkajšie či sezónne vplyvy\nPorovnajte nasadenia, zmeny cien a kampaní, fakturačné cykly, sviatky a vplyv dňa v týždni.\n\n## 4. Poradie hypotéz a overenie\nZoraďte 2 až 4 hypotézy podľa pravdepodobnosti a dosahu. Pre každú uveďte presný dopyt SQL, kontrolu panela alebo hľadanie v protokoloch na potvrdenie či vyvrátenie a osobu na okamžité preverenie. Oddeľte overené zistenia od otvorených hypotéz."
  }
} satisfies SkillTemplatePack;
