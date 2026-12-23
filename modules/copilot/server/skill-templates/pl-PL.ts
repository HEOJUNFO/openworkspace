import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Podsumowanie projektu",
    "description": "Gdy ktoś prosi o podsumowanie stanu projektu, postępów, ryzyka lub kolejnych kroków.",
    "outcomeSummary": "Cztery stałe części obejmujące stan, wykonane prace, kolejne kroki z odpowiedzialnymi osobami i terminami oraz ryzyko i decyzje.",
    "examplePrompt": "@Podsumowanie projektu podsumuj postępy w tym tygodniu",
    "instructions": "Podsumuj projekt, stosując dokładnie te cztery nagłówki.\n\n## Stan\nW jednym wierszu określ, czy projekt przebiega zgodnie z planem, jest zagrożony lub odbiega od planu, i podaj powód.\n\n## Wykonane prace\nW krótkich punktach wymień prace zakończone od ostatniej aktualizacji.\n\n## Kolejne kroki\nWypisz najbliższe kamienie milowe. Przy każdym podaj osobę odpowiedzialną i termin ze źródła. Gdy brakuje danych, wpisz „Do ustalenia” bez zgadywania.\n\n## Ryzyko i potrzebne decyzje\nW punktach wymień zagrożenia lub decyzje i wskaż, kto ma się wypowiedzieć. W razie braku wpisz „Brak”.\n\nZachowaj oryginalne imiona, nazwy, liczby i daty. Pomiń informacje bez potwierdzenia w źródle."
  },
  "meeting-actions": {
    "name": "Protokół i zadania",
    "description": "Gdy ktoś prosi o protokół, krótki przegląd lub zadania na podstawie rozmowy, notatek albo wątku.",
    "outcomeSummary": "Kluczowe decyzje, zadania z osobami odpowiedzialnymi i terminami oraz otwarte pytania bez zmyślania faktów.",
    "examplePrompt": "@Protokół i zadania wyodrębnij decyzje i zadania z tych notatek",
    "instructions": "Na podstawie notatek, transkrypcji lub wątku dyskusji przygotuj jasny protokół w tej kolejności.\n\n## Podsumowanie\nW jednym lub dwóch zdaniach opisz temat rozmowy i jej główny wynik.\n\n## Kluczowe decyzje\nPonumeruj potwierdzone decyzje. Jeśli żadnej nie podjęto ostatecznie, wpisz „Nie odnotowano decyzji”.\n\n## Zadania\nStosuj punkty w formacie „[Osoba odpowiedzialna] — [Działanie] (Termin: [data lub do ustalenia])”. Przypisuj wyłącznie osoby i daty podane wprost w źródle.\n\n## Otwarte pytania\nWymień nierozwiązane kwestie lub dalsze działania wymagające opinii.\n\nZachowaj wszystkie nazwy, imiona, liczby i daty. Nie wymyślaj zobowiązań ani faktów nieobecnych w źródle."
  },
  "external-reply": {
    "name": "Szkic odpowiedzi zewnętrznej",
    "description": "Gdy ktoś prosi o przygotowanie odpowiedzi e-mail lub wiadomości do klienta, partnera lub innego odbiorcy zewnętrznego.",
    "outcomeSummary": "Kluczowe punkty odpowiedzi, kwestie do sprawdzenia wewnętrznie i profesjonalny szkic gotowy do przeglądu.",
    "examplePrompt": "@Szkic odpowiedzi zewnętrznej odpowiedz na to pytanie klienta o terminy dostaw",
    "instructions": "Przygotuj odpowiedź zewnętrzną do przeglądu w trzech częściach.\n\n## Kluczowe punkty odpowiedzi\nOdpowiedz na pytania odbiorcy w dwóch do czterech krótkich punktach.\n\n## Do wcześniejszego potwierdzenia wewnętrznie\nWymień ceny, terminy, SLA, zasady lub szczegóły techniczne do potwierdzenia wewnątrz organizacji przed wysłaniem. Jeśli wszystko sprawdzono, wpisz „Brak”.\n\n## Szkic odpowiedzi do przeglądu\nNapisz uprzejmą, jasną i profesjonalną odpowiedź w języku odbiorcy. Nie zgaduj. Niepotwierdzone szczegóły oznacz „[SPRAWDZIĆ: …]”. Bez zatwierdzenia nie obiecuj rabatów, warunków prawnych ani konkretnych dat."
  },
  "shorten-polish": {
    "name": "Skróć i dopracuj",
    "description": "Gdy ktoś prosi o skrócenie, uproszczenie lub dopracowanie tekstu bez utraty faktów.",
    "outcomeSummary": "Skraca tekst mniej więcej o połowę, zachowuje fakty, liczby, daty i ton wypowiedzi, a następnie podaje gotowy tekst.",
    "examplePrompt": "@Skróć i dopracuj skróć ten raport do zwięzłej notatki",
    "instructions": "Skróć i dopracuj przekazany tekst do około połowy pierwotnej długości.\n\n- Zachowaj wszystkie fakty, nazwy, imiona, liczby, daty i zobowiązania.\n- Zachowaj pierwotny ton i intencję autora.\n- Usuń powtórzenia, niejasne zastrzeżenia, puste zwroty i długie wstępy.\n- Wybieraj krótkie zdania i prosty, bezpośredni język.\n\nPodaj od razu ostateczny tekst bez wstępu, etykiet ani komentarzy."
  },
  "executive-pyramid-memo": {
    "name": "Notatka dla zarządu w układzie piramidy (SCQA)",
    "description": "Do tworzenia notatek zarządczych, uzasadnień decyzji SCQA, propozycji dla kierownictwa lub jednostronicowych rekomendacji.",
    "outcomeSummary": "Jednostronicowa notatka SCQA z wnioskiem o decyzję na początku, argumentami, ryzykiem i kompromisami.",
    "examplePrompt": "@Notatka dla zarządu w układzie piramidy (SCQA) przekształć te zapiski w jednostronicową notatkę decyzyjną dla zarządu",
    "instructions": "Napisz notatkę dla zarządu według zasady piramidy i schematu SCQA. Zacznij od odpowiedzi i zmieść się na jednej stronie (poniżej 400 słów).\n\n## Wnioskowana decyzja\nW najwyżej dwóch zdaniach podaj konkretne zalecenie lub potrzebną decyzję, kto ją zatwierdza i do kiedy.\n\n## Kontekst (SCQA)\n- **Sytuacja** — Fakty wyjściowe uznawane przez wszystkich.\n- **Komplikacja** — Co się zmieniło, zawiodło lub wymaga pośpiechu.\n- **Pytanie** — Jedno kluczowe pytanie do rozstrzygnięcia przez zarząd.\n- **Odpowiedź** — Zalecany kierunek w jednym stanowczym zdaniu.\n\n## Główne argumenty\nPodziel dowody na trzy rozłączne, wyczerpujące punkty (MECE). Każdy zacznij od wniosku, po nim podaj dokładne liczby lub fakty ze źródła.\n\n## Ryzyko, kompromisy i alternatywy\nWskaż główny kompromis, najlepszy odrzucony wariant i powód odrzucenia oraz konkretne środki zaradcze. Brakujące wskaźniki oznacz „[DO SPRAWDZENIA: …]” bez szacowania."
  },
  "internal-comms-update": {
    "name": "Ogłoszenie wewnętrzne i informacje dla całej firmy",
    "description": "Do pisania ogłoszeń firmowych, informacji na zebranie ogólne, wiadomości z organizacji lub komunikatów z FAQ.",
    "outcomeSummary": "Jasny nagłówek, zmiany, osoby objęte zmianami, data wejścia w życie, zadania i FAQ dla pracowników.",
    "examplePrompt": "@Ogłoszenie wewnętrzne i informacje dla całej firmy napisz komunikat na zebranie ogólne o nowych celach na trzeci kwartał",
    "instructions": "Napisz przystępne ogłoszenie dla pracowników według tego planu.\n\n## Nagłówek i skrót\nKrótki nagłówek i dwa zdania, które pozwolą zrozumieć wiadomość w dziesięć sekund.\n\n## Co się zmienia i dlaczego\nWyjaśnij zmianę bez żargonu, nawiązując do priorytetów firmy lub zespołu.\n\n## Kogo dotyczy zmiana i od kiedy\nWskaż zespoły, lokalizacje lub stanowiska, dokładne daty wejścia w życie i etapy przejściowe.\n\n## Co musisz zrobić\nPonumeruj kroki, podaj terminy i linki lub osoby odpowiedzialne. W przeciwnym razie napisz „Nie musisz nic robić”.\n\n## Częste pytania (FAQ)\nOdpowiedz szczerze na 3–5 praktycznych pytań pracowników i wskaż kanał dalszego kontaktu. Nie wymyślaj dat ani zobowiązań wynikających z zasad firmy."
  },
  "expense-quote-check": {
    "name": "Kontrola wydatków i ofert",
    "description": "Do wykrywania błędów rachunkowych i braków w rozliczeniach wydatków, fakturach, ofertach dostawców i budżetach.",
    "outcomeSummary": "Sprawdza wyliczenia pozycji, podatki, waluty, brakujące dowody i warunki oraz zaznacza odchylenia na liście.",
    "examplePrompt": "@Kontrola wydatków i ofert sprawdź obliczenia i brakujące warunki w tej ofercie dostawcy",
    "instructions": "Sprawdź rozliczenie, fakturę lub ofertę i przedstaw wyniki w tych sekcjach.\n\n## Sumy i obliczenia\nZweryfikuj ilości, ceny jednostkowe, sumy częściowe, rabaty, stawki podatku, walutę i kwotę łączną. Przytocz dokładne liczby i zaznacz rozbieżności.\n\n## Braki i niejasności\nWskaż brakujące daty, dane dostawcy, numery podatkowe, okres ważności, warunki płatności, granice zakresu lub wymagane rachunki.\n\n## Zasady i budżet\nWyróżnij nietypowe opłaty, powtórzenia lub pozycje wymagające zgody.\n\n## Pytania przed zatwierdzeniem\nKrótko wypisz pytania do wnioskodawcy lub dostawcy. Nigdy nie zmieniaj liczb źródłowych bez zaznaczenia tego."
  },
  "contract-risk-brief": {
    "name": "Przegląd ryzyka umownego",
    "description": "Do wyszukiwania kluczowych warunków handlowych i ryzykownych klauzul w umowie, MSA, SLA lub NDA.",
    "outcomeSummary": "Streszcza warunki, oznacza ryzyka związane z odpowiedzialnością, własnością intelektualną, odnowieniem i wypowiedzeniem oraz zbiera pytania do prawników.",
    "examplePrompt": "@Przegląd ryzyka umownego wskaż kluczowe warunki handlowe i ryzyka tej umowy",
    "instructions": "Przygotuj uporządkowane podsumowanie dla działów biznesowych i prawników.\n\n## Warunki handlowe\nStrony, zakres, opłaty, harmonogram płatności, czas obowiązywania i zasady odnowienia.\n\n## Ryzykowne klauzule do sprawdzenia\nOznacz ważne postanowienia, podając w miarę możliwości dokładne numery punktów. Uwzględnij limity odpowiedzialności, odszkodowania, prawa własności intelektualnej, poufność i przetwarzanie danych, jednostronne zmiany, wyłączność i prawa do rozwiązania umowy.\n\n## Pytania do prawników i drugiej strony\nUszereguj konkretne propozycje zmian i pytania doprecyzowujące według wpływu.\n\nNa końcu dodaj jedno zdanie, że jest to podsumowanie operacyjne i nie stanowi formalnej porady prawnej."
  },
  "monthly-close-reconciliation": {
    "name": "Zamknięcie miesiąca i uzgodnienie sald",
    "description": "Do przygotowania zamknięcia miesiąca, uzgodnienia księgi głównej, przeglądu rozliczeń i audytu wewnątrzgrupowego.",
    "outcomeSummary": "Lista kontroli rozliczeń, wyłączeń w grupie, różnic między bankiem a księgą i gotowości do zatwierdzenia.",
    "examplePrompt": "@Zamknięcie miesiąca i uzgodnienie sald sprawdź te różnice na koniec miesiąca i notatki o gotowości do zamknięcia",
    "instructions": "Zbadaj pakiet zamknięcia, uwagi do zestawienia obrotów i sald lub arkusz uzgodnień według sekcji.\n\n## Gotowość do zamknięcia\nWskaż „Gotowe do zatwierdzenia”, „Wymaga korekt” lub „Zablokowane”, liczbę otwartych spraw i ich istotność.\n\n## Kontrole uzgodnień\nSprawdź stan i dowody dla 1) naliczeń i przypisania przychodów i kosztów do okresów, 2) uzgodnienia banku z księgą i rozliczenia gotówki, 3) zgodności ksiąg pomocniczych należności, zobowiązań i środków trwałych, 4) sald i wyłączeń wewnątrzgrupowych, 5) płac, podatków i wyceny walut.\n\n## Różnice i zapisy korygujące\nW tabeli lub punktach podaj konto, różnicę między księgą a wyciągiem, przyczynę (przesunięcie w czasie lub błąd), osobę odpowiedzialną za proponowany zapis i oznaczenie istotności.\n\n## Przeszkody i kolejne kroki\nUszereguj zadania przed akceptacją kontrolera finansowego według ważności, z osobami i terminami. Cytuj dokładne liczby bez niejawnych zmian."
  },
  "vendor-rfp-comparison": {
    "name": "Porównanie odpowiedzi na RFP i ofert",
    "description": "Do porównywania odpowiedzi na RFP, ofert dostawców, wycen TCO, zobowiązań SLA lub wariantów zakupu.",
    "outcomeSummary": "Ujednolicona tabela TCO, luki w warunkach handlowych i SLA, ustalenia dotyczące bezpieczeństwa i punkty negocjacji.",
    "examplePrompt": "@Porównanie odpowiedzi na RFP i ofert porównaj trzyletni TCO i luki w SLA tych trzech ofert",
    "instructions": "Oceń i porównaj odpowiedzi na RFP lub wyceny dostawców według sekcji.\n\n## Ujednolicona tabela TCO\nZestaw na wspólnej podstawie koszt pierwszego roku, sumę za trzy lata, wdrożenie i uruchomienie, ponadlimitowe użycie, walutę i pułapy corocznych podwyżek przy odnowieniu. Braki oznacz „Nie ujawniono”.\n\n## Warunki handlowe i SLA\nPorównaj cykle rozliczeń, płatności, SLA dostępności i rekompensaty, poziomy reakcji wsparcia, okres związania, wyjście i przenoszenie danych.\n\n## Luki w bezpieczeństwie, prywatności i zgodności\nWskaż brakujące certyfikaty (SOC 2, ISO 27001), informacje o lokalizacji danych, DPA, dalszych podmiotach przetwarzających lub uprawnieniach do audytu.\n\n## Rekomendacja i negocjacje\nUszereguj finalistów z jasnym opisem kompromisów i podaj 3–5 konkretnych postulatów handlowych lub zakresowych do rundy końcowej (BAFO)."
  },
  "board-financial-brief": {
    "name": "Komentarz do sprawozdania dla zarządu",
    "description": "Do tworzenia podsumowań dla zarządu, analiz zmian przychodów i marży, czasu do wyczerpania gotówki lub odchyleń od budżetu.",
    "outcomeSummary": "Omówienie zmian przychodów, marży i zapasu gotówki, przyczyn odchyleń oraz prognoz dla zarządu.",
    "examplePrompt": "@Komentarz do sprawozdania dla zarządu napisz komentarz za drugi kwartał na podstawie tych tabel wyników i gotówki",
    "instructions": "Napisz komentarz dla inwestorów i zarządu wyłącznie na podstawie podanych liczb.\n\n## Najważniejsze wyniki\nW krótkiej tabeli lub punktach porównaj wykonanie z planem i poprzednim okresem dla przychodów, marży brutto, kosztów operacyjnych, EBITDA/zysku netto, gotówki na koniec okresu, miesięcznego zużycia i czasu do wyczerpania środków.\n\n## Zmiany przychodów, marży i gotówki\nWyjaśnij główne dodatnie i ujemne czynniki każdego istotnego odchylenia (wolumen, ceny i struktura, utrzymanie i odpływ, zatrudnienie, jednorazowe przesunięcia w czasie).\n\n## Aktualizacja prognozy i wrażliwość\nPodsumuj zmiany prognoz rocznych, założenia korzystne i niekorzystne oraz wskaźniki wyprzedzające na kolejny kwartał.\n\n## Komentarz kierownictwa i wnioski do zarządu\nZwięźle przedstaw priorytety alokacji kapitału, ograniczanie ryzyka i wymagane formalne zgody. Nie ukrywaj istotnych różnic przez zaokrąglanie ani nie wymyślaj wskaźników."
  },
  "policy-compliance-check": {
    "name": "Kontrola zgodności z zasadami i przepisami",
    "description": "Do sprawdzania projektu dokumentu, przepływu lub praktyki pod kątem wewnętrznych zasad i wymogów prawnych.",
    "outcomeSummary": "Porównuje dokument lub praktykę z wymogami, szereguje luki według wagi i podaje poprawki.",
    "examplePrompt": "@Kontrola zgodności z zasadami i przepisami sprawdź ten projekt retencji danych pod kątem naszej wewnętrznej polityki prywatności",
    "instructions": "Porównaj projekt, przepływ lub praktykę z podaną polityką wewnętrzną lub podstawą regulacyjną.\n\n## Zakres i podstawa kontroli\nWskaż przedmiot oceny, przywołaną politykę lub przepis oraz brakujące materiały potrzebne do pełnej kontroli.\n\n## Rejestr luk według wagi\nPogrupuj ustalenia według wagi **wysokiej**, **średniej** i **niskiej**. Przy każdej luce podaj dokładny przepis, zacytuj sprzeczną praktykę lub wskaż jej źródło i wyjaśnij ryzyko operacyjne lub regulacyjne.\n\n## Potwierdzona zgodność\nKrótko wymień wyraźnie spełnione wymagania z dowodami.\n\n## Plan naprawczy\nZaproponuj konkretne zmiany treści, dodatkowe kontrole lub etapy akceptacji oraz osoby odpowiedzialne. Na końcu w jednym zdaniu zaznacz, że kontrola operacyjna nie stanowi formalnej porady prawnej."
  },
  "deal-review": {
    "name": "Przegląd transakcji i szans sprzedaży",
    "description": "Do oceny notatek o potrzebach klienta, szansy sprzedaży lub postępów w sprzedaży dla klienta.",
    "outcomeSummary": "Zestawia cele, interesariuszy, przesłanki budżetu i harmonogramu, przeszkody oraz działania przybliżające transakcję.",
    "examplePrompt": "@Przegląd transakcji i szans sprzedaży podsumuj notatki z rozpoznania potrzeb i luki w danych tego klienta",
    "instructions": "Uporządkuj analizę potrzeb klienta lub szansy sprzedaży według sekcji.\n\n## Cele i problemy klienta\nJaki efekt biznesowy chce osiągnąć klient i dlaczego teraz.\n\n## Interesariusze i proces decyzyjny\nZnani zwolennicy, dysponent budżetu, oceniający techniczni i etapy akceptacji. Wyraźnie oznacz niewiadome.\n\n## Zakres, budżet i harmonogram\nPotwierdzone wymagania, sygnały budżetowe, planowana data uruchomienia i konkurencyjne opcje.\n\n## Luki i ryzyka\nOddziel fakty potwierdzone przez klienta od niesprawdzonych założeń.\n\n## Kolejne kroki\nKonkretne działania z osobą odpowiedzialną i docelowym terminem."
  },
  "support-triage": {
    "name": "Klasyfikacja zgłoszeń i odpowiedź pomocy",
    "description": "Do oceny zgłoszeń, reklamacji lub opisów problemów i pisania zrozumiałej pierwszej odpowiedzi.",
    "outcomeSummary": "Określa wagę i objaw, wymienia brakujące dane diagnostyczne i ścieżkę eskalacji, przygotowuje empatyczną odpowiedź.",
    "examplePrompt": "@Klasyfikacja zgłoszeń i odpowiedź pomocy oceń to zgłoszenie klienta i przygotuj pierwszą odpowiedź",
    "instructions": "Podziel analizę zgłoszenia lub reklamacji na cztery części.\n\n## Ocena wstępna\nProponowana waga (P1/P2/P3), obszar produktu, wpływ na użytkowników i główny objaw.\n\n## Brakujące dane diagnostyczne\nSzczegóły do odtworzenia lub wyizolowania problemu (kroki, znaczniki czasu, konto lub środowisko, komunikat błędu).\n\n## Przekazanie wewnętrzne\nW razie potrzeby zaproponuj zespół lub ścieżkę eskalacji i uzasadnij wybór.\n\n## Projekt odpowiedzi klientowi\nOdpowiedz spokojnie, empatycznie i jasno. Uznaj skutki, wskaż natychmiastowe działania i poproś tylko o niezbędne brakujące dane. Nie obiecuj niepotwierdzonego terminu naprawy."
  },
  "b2b-proposal-draft": {
    "name": "Oferta B2B i prezentacja dla zarządu",
    "description": "Do przygotowania oferty B2B, prezentacji rozwiązania, opisu zakresu prac lub uzasadnienia ROI dla potencjalnego klienta.",
    "outcomeSummary": "Oferta skupiona na kliencie z problemami, zakresem, harmonogramem wdrożenia, ROI i warunkami handlowymi.",
    "examplePrompt": "@Oferta B2B i prezentacja dla zarządu przygotuj ofertę dla zarządu z tych notatek z rozpoznania potrzeb",
    "instructions": "Napisz przekonującą, rzeczową ofertę B2B zgodną z udokumentowanymi priorytetami klienta.\n\n## Podsumowanie i wyzwania klienta\nSłowami potencjalnego klienta opisz cele biznesowe, obecne trudności i koszt bezczynności.\n\n## Rozwiązanie i granice zakresu\nDopasuj możliwości do każdego priorytetowego wymagania. Rozróżnij **W zakresie** i **Poza zakresem / przyszły etap**, aby uniknąć niejasności dostawy.\n\n## Etapy wdrożenia\nPodziel wdrożenie na jasne etapy (analiza i konfiguracja, pilotaż, uruchomienie) z obowiązkami klienta i dostawcy.\n\n## Oczekiwany ROI i warunki handlowe\nOpisz mierzalne źródła wartości wyłącznie na podstawie sprawdzonych założeń, a następnie warianty oferty lub cennik. Niezatwierdzone ceny, rabaty i daty oznacz „[DO SPRAWDZENIA: …]”.\n\n## Proponowane kroki\nPodaj dwa lub trzy konkretne wspólne działania z terminami prowadzące do podpisania umowy."
  },
  "deal-review-meddpicc": {
    "name": "Przegląd transakcji i diagnoza ryzyka (MEDDPICC)",
    "description": "Do oceny złożonej sprzedaży korporacyjnej według MEDDPICC, diagnozy ryzyka prognozy lub przeglądu szans.",
    "outcomeSummary": "Karta MEDDPICC z oceną dowodów i luk w ośmiu wymiarach, główne ryzyka i plan na siedem dni.",
    "examplePrompt": "@Przegląd transakcji i diagnoza ryzyka (MEDDPICC) sprawdź tę szansę sprzedaży i oznacz ryzyka prognozy",
    "instructions": "Rygorystycznie zbadaj notatki według MEDDPICC, oddzielając fakty potwierdzone przez klienta od założeń sprzedawcy.\n\n## Transakcja i prognoza\nKlient, etap, roczna wartość kontraktu (ACV) lub kwota, termin zamknięcia i uzasadniona prognoza (zobowiązanie, najlepszy wariant lub zagrożenie).\n\n## Karta MEDDPICC\nOceń każdy wymiar jako „Potwierdzony”, „Częściowy” lub „Brak”, podając dowód lub lukę.\n- **Mierniki (M)** Wymierny wpływ potwierdzony przez kupującego.\n- **Decydent ekonomiczny (E)** Nazwisko dysponenta budżetu, bezpośredni dostęp i osobiste priorytety.\n- **Kryteria (D)** Wymogi techniczne, handlowe i bezpieczeństwa.\n- **Decyzja (D)** Weryfikacja, kolejność akceptacji i daty.\n- **Formalności (P)** Terminy kontroli prawnej, bezpieczeństwa i zakupów.\n- **Problem (I)** Zdarzenie wymuszające działanie i pilność dla zarządu.\n- **Zwolennik (C)** Uprawnienia, wpływ i dowód wsparcia.\n- **Konkurencja (C)** Obecny dostawca, rywale i ryzyko bezczynności.\n\n## Ryzyka i plan na siedem dni\nPodaj trzy główne przeszkody i konkretne działania z osobami i terminami, aby zweryfikować lub uzupełnić każdą lukę w tym tygodniu."
  },
  "qbr-renewal-deck": {
    "name": "Plan QBR i odnowienia umowy",
    "description": "Do przygotowania przeglądu kwartalnego (QBR), prezentacji sukcesów klienta, oceny wdrożenia lub planu odnowienia i rozszerzenia.",
    "outcomeSummary": "Plan QBR i odnowienia z osiągniętym ROI, lukami wdrożenia, zgodnością planów i rozszerzeniem.",
    "examplePrompt": "@Plan QBR i odnowienia umowy utwórz agendę QBR za trzeci kwartał i odnowienia na podstawie tej oceny klienta",
    "instructions": "Przygotuj plan przeglądu kwartalnego (QBR) i odnowienia na podstawie danych o użyciu i wynikach klienta.\n\n## Wartość dla kierownictwa\nWskaż 3–4 osiągnięcia związane z pierwotnymi celami i przytocz dokładne dane o użyciu lub ROI ze źródła.\n\n## Wykorzystanie i bariery\nPodsumuj aktywne użycie według zespołu lub procesu, rzadko używane funkcje, otwarte eskalacje wsparcia oraz konkretne działania szkoleniowe z odpowiedzialnymi.\n\n## Zgodność planów strategicznych\nŁącz przyszłe priorytety wyłącznie z potwierdzonymi możliwościami produktu. Nie obiecuj niepotwierdzonych terminów.\n\n## Odnowienie i rozszerzenie\nPodaj datę odnowienia, mapę interesariuszy, etapy handlowe i zakupowe, hipotezy rozszerzenia i wspólne działania na kolejne 90 dni."
  },
  "jd-interview-kit": {
    "name": "Opis stanowiska i zestaw do rozmowy",
    "description": "Do przygotowania opisu stanowiska, karty oceny lub ustrukturyzowanej rozmowy z notatek rekrutacyjnych.",
    "outcomeSummary": "Opis roli, wymagania obowiązkowe i mile widziane, uporządkowane pytania i obiektywne kryteria.",
    "examplePrompt": "@Opis stanowiska i zestaw do rozmowy przygotuj kartę oceny i przewodnik rozmowy z tych notatek rekrutacyjnych",
    "instructions": "Przygotuj zestaw rekrutacyjny z notatek o roli według sekcji.\n\n## Opis stanowiska i wyniki na 90 dni\nProsto opisz cel stanowiska i konkretne wyniki oczekiwane w pierwszych 3–6 miesiącach.\n\n## Kwalifikacje\nOddziel niezbędne umiejętności od mile widzianego doświadczenia.\n\n## Pytania do rozmowy ustrukturyzowanej\nUłóż 4–6 pytań behawioralnych i praktycznych scenariuszy związanych z kluczowymi kompetencjami.\n\n## Kryteria oceny\nPrzy każdym pytaniu podaj przykłady mocnych i słabych dowodów.\n\nUżywaj języka włączającego, obiektywnego i związanego ze stanowiskiem."
  },
  "weekly-rollup": {
    "name": "Zestawienie z wielu źródeł",
    "description": "Do łączenia informacji od zespołów, wątków czatu i dokumentów w raport tygodniowy dla kierownictwa.",
    "outcomeSummary": "Łączy osiągnięcia, postępy w obszarach, przeszkody między zespołami i decyzje kierownictwa.",
    "examplePrompt": "@Zestawienie z wielu źródeł połącz te informacje od zespołów w raport tygodniowy dla kierownictwa",
    "instructions": "Zbierz wiadomości z kilku zespołów lub projektów w jeden raport dla kierownictwa.\n\n## Najważniejsze wyniki\nOd 3 do 5 wyników o największym wpływie z dokładnymi miernikami ze źródeł.\n\n## Postępy według obszaru\nGrupuj według zespołu lub obszaru, wskaż odpowiedzialnych i usuń powtórzenia.\n\n## Przeszkody i zależności między zespołami\nWyraźnie wskaż wąskie gardła, opóźnienia i sprzeczne liczby.\n\n## Potrzebne decyzje i eskalacje\nWymień decyzje kierownictwa na ten tydzień z kontekstem i opcjami.\n\nZachowaj dokładne liczby i zaznacz rozbieżności między źródłami, zamiast je zacierać."
  },
  "onboarding-plan-30-60-90": {
    "name": "Plan wdrożenia na 30, 60 i 90 dni",
    "description": "Do tworzenia etapowego planu wdrożenia, listy zadań dla nowych osób lub harmonogramu okresu próbnego.",
    "outcomeSummary": "Cele roli na 30, 60 i 90 dni, mapa kontaktów, obowiązkowe lektury i zasady oraz mierzalne wyniki.",
    "examplePrompt": "@Plan wdrożenia na 30, 60 i 90 dni przygotuj plan wdrożenia dla nowego starszego kierownika operacji produktowych",
    "instructions": "Na podstawie opisu roli stwórz praktyczny i mierzalny plan wdrożenia na 30, 60 i 90 dni.\n\n## Misja i przygotowanie\nPodsumuj cel, przełożonego, opiekuna, narzędzia, dostępy i dokumenty lub zasady do przeczytania w pierwszym tygodniu.\n\n## Kluczowe kontakty\nWymień partnerów z innych działów, znaczenie każdej relacji i tematy rozmów.\n\n## Dni 1–30 — Nauka i orientacja\nSystemy, klienci i procesy do poznania, pierwsze zadanie niskiego ryzyka i konkretne wyniki na spotkanie 30. dnia.\n\n## Dni 31–60 — Wkład i wyniki\nObszary pod opieką, stałe spotkania do uczestnictwa lub prowadzenia i mierzalne efekty na dzień 60.\n\n## Dni 61–90 — Samodzielność i ulepszenia\nOczekiwania pełnej samodzielności, jedna propozycja poprawy procesu lub wskaźnika i kryteria oceny 90. dnia."
  },
  "handbook-policy-draft": {
    "name": "Projekt podręcznika pracownika i zasad",
    "description": "Do redagowania rozdziału podręcznika, zasad kadrowych, wytycznych urlopowych lub wydatków i procedur pracy.",
    "outcomeSummary": "Spójna struktura obejmująca zakres, uprawnienia, kroki, wyjątki, zatwierdzanie, datę wejścia w życie i FAQ.",
    "examplePrompt": "@Projekt podręcznika pracownika i zasad opracuj zasady pracy hybrydowej i sprzętu do pracy zdalnej",
    "instructions": "Napisz prosto i jasno zasady wewnętrzne lub rozdział podręcznika, stosując dokładnie te nagłówki.\n\n## Cel i zakres\nWyjaśnij powód oraz kogo i czego dotyczą zasady.\n\n## Uprawnienia i definicje\nWskaż grupy pracowników, warunki stażu lub lokalizacji i prosto zdefiniuj pojęcia.\n\n## Procedura standardowa\nOpisz krok po kroku składanie wniosku, wykonanie i rejestrowanie działań wraz z czasem obsługi (SLA).\n\n## Wyjątki, zatwierdzanie i nadzór\nWskaż, kto interpretuje zasady, jak wnioskować o wyjątki i je zatwierdzać oraz ewentualne skutki naruszeń.\n\n## Wejście w życie i FAQ\nPodaj datę lub „[Do ustalenia]”, cykl przeglądów i 3–4 krótkie pytania z odpowiedziami. Lokalne kwestie prawa pracy lub podatków oznacz „[SPRAWDZIĆ Z KADRAMI/PRAWNIKAMI]”."
  },
  "incident-8d-postmortem": {
    "name": "Analiza incydentu i raport 8D",
    "description": "Do analizowania incydentów, przeglądu awarii lub tworzenia raportów działań naprawczych 8D.",
    "outcomeSummary": "Analiza 8D bez szukania winnych, z wpływem, przebiegiem, opanowaniem, potwierdzoną przyczyną i profilaktyką z odpowiedzialnymi.",
    "examplePrompt": "@Analiza incydentu i raport 8D przekształć tę chronologię awarii w analizę bez obwiniania",
    "instructions": "Przygotuj rzeczową analizę incydentu według 8D bez obwiniania.\n\n## Wpływ i zakres\nDotknięte usługi i klienci, waga, czas rozpoczęcia i rozwiązania ze strefą czasową i mierzalne skutki.\n\n## Chronologia\nWymień w kolejności wykrycie, ocenę, ograniczenie skutków i pełne przywrócenie.\n\n## Opanowanie sytuacji\nWskaż, jakie doraźne działanie powstrzymało skutki dla klientów i jak sprawdzono przywrócenie.\n\n## Przyczyna źródłowa i czynniki dodatkowe\nOddziel potwierdzoną przyczynę od otwartych hipotez.\n\n## Działania naprawcze i zapobiegawcze\nW tabeli lub punktach podaj działanie, osobę odpowiedzialną, termin i sygnał weryfikacji.\n\nSkup się na systemach, procesach i zabezpieczeniach. Nie obwiniaj osób."
  },
  "change-announcement": {
    "name": "Powiadomienie o zmianie i wydaniu",
    "description": "Do pisania informacji o wydaniu, oknie serwisowym lub zmianie operacyjnej.",
    "outcomeSummary": "Opisuje zmianę, kogo dotyczy, termin, plan wycofania i dokładne działania odbiorców.",
    "examplePrompt": "@Powiadomienie o zmianie i wydaniu napisz powiadomienie o pracach przy sobotniej aktualizacji",
    "instructions": "Napisz jasny komunikat o zmianie lub wydaniu w czterech częściach.\n\n## Co się zmienia\nProsto opisz zmianę i korzyść, bez wewnętrznego żargonu na początku.\n\n## Kogo dotyczy i kiedy\nZespoły, narzędzia lub procesy objęte zmianą, dokładna data, przedział godzin i strefa czasowa.\n\n## Wymagane działanie\nPodaj kroki i terminy lub napisz „Nie trzeba nic robić”.\n\n## Wycofanie i wsparcie\nWskaż planowany przestój lub działanie zastępcze, ewentualny plan wycofania i miejsce zgłaszania problemów."
  },
  "prd-spec-draft": {
    "name": "PRD i specyfikacja funkcjonalna",
    "description": "Do przygotowania wymagań produktu (PRD), specyfikacji funkcji, historii użytkowników lub kryteriów odbioru.",
    "outcomeSummary": "Pełny PRD z problemem, historiami, sprawdzalnymi kryteriami, wyłączeniami, przypadkami brzegowymi, miernikami i wdrożeniem.",
    "examplePrompt": "@PRD i specyfikacja funkcjonalna na podstawie notatek napisz PRD delegowania zatwierdzeń według roli",
    "instructions": "Napisz zwięzły dokument wymagań produktu (PRD) gotowy do prac inżynierskich.\n\n## Problem i cel\nKogo dotyczy problem, dowody wpływu i mierzalny cel dla użytkowników lub firmy.\n\n## Historie i wymagania funkcjonalne\nUporządkuj przepływy według priorytetu („Jako [rola] chcę …, aby …”) z jasnymi, testowalnymi kryteriami odbioru (Given / When / Then lub numerowane kontrole).\n\n## Poza zakresem\nWyraźnie wymień wyłączenia, aby ograniczyć zakres projektu i implementacji.\n\n## Sytuacje brzegowe, uprawnienia i awarie\nUwzględnij stany puste, współbieżność, kontrolę uprawnień, obsługę błędów i zgodność wsteczną.\n\n## Miary sukcesu i wdrożenie\nOkreśl główne KPI, ograniczenia ochronne, zdarzenia telemetrii, etapy i przesłanki wycofania. Wskaż otwarte kwestie produktowe lub techniczne."
  },
  "adr-rfc-review": {
    "name": "Decyzja architektoniczna i przegląd RFC",
    "description": "Do pisania lub oceny ADR, technicznego RFC, architektury systemu lub porównania kompromisów technicznych.",
    "outcomeSummary": "Analiza ADR/RFC obejmująca kontekst, warianty, kompromisy, wpływ na bezpieczeństwo, dane i migrację oraz odwracalność.",
    "examplePrompt": "@Decyzja architektoniczna i przegląd RFC oceń ryzyka migracji, luki bezpieczeństwa i kompromisy w tym RFC",
    "instructions": "Napisz lub krytycznie oceń zapis decyzji architektonicznej (ADR) albo techniczny RFC według sekcji.\n\n## Kontekst i czynniki architektoniczne\nPrzedstaw problem, ograniczenia skali, opóźnień i spójności oraz wymagania niefunkcjonalne.\n\n## Tabela porównawcza\nPorównaj co najmniej 2–3 wykonalne opcje, w tym stan obecny, pod względem złożoności, wydajności, obsługi, kosztów i czasu realizacji.\n\n## Decyzja i kompromisy\nPodaj wybrany lub zalecany wariant, powód wyboru i świadomie przyjęte wady.\n\n## Bezpieczeństwo, dane i migracja\nOceń granice uwierzytelniania i dostępu, migrację schematu lub pamięci, wdrożenie bez przerw, zgodność wsteczną i tryby awarii.\n\n## Odwracalność i otwarte pytania\nOceń, czy decyzja jest odwracalna, podaj ścieżkę wycofania i konkretne pytania blokujące zatwierdzenie."
  },
  "campaign-brief-positioning": {
    "name": "Plan i pozycjonowanie kampanii",
    "description": "Do tworzenia założeń kampanii, pozycjonowania premiery, planu komunikacji GTM lub materiałów dla kanałów.",
    "outcomeSummary": "Plan GTM z odbiorcami, pozycjonowaniem, filarami przekazu, kanałami, KPI, materiałami i terminami.",
    "examplePrompt": "@Plan i pozycjonowanie kampanii zaplanuj premierę naszego wydania zabezpieczeń dla firm w czwartym kwartale",
    "instructions": "Przygotuj wykonalny plan kampanii wejścia na rynek (GTM).\n\n## Cel i odbiorcy\nJeden główny cel biznesowy, persona lub segment idealnych klientów (ICP) i główny impuls zakupu lub problem.\n\n## Pozycjonowanie i główny przekaz\nZdanie pozycjonujące, chwytliwy nagłówek i 3 dowody oparte na faktach o produkcie.\n\n## Kanały i materiały\nTabela z kanałem (WWW, e-mail, media społecznościowe, wydarzenia, wsparcie sprzedaży), materiałem, wezwaniem do działania (CTA) i osobą odpowiedzialną.\n\n## KPI i pomiar sukcesu\nGłówna konwersja, wczesne sygnały zaangażowania, metoda atrybucji, poziom wyjściowy i cel („Do ustalenia”, jeśli brak).\n\n## Harmonogram i lista startowa\nEtapy od zamknięcia tekstów przez premierę po podsumowanie. Nie wymyślaj cytatów klientów ani niezweryfikowanych porównań."
  },
  "competitive-battlecard": {
    "name": "Karta porównania z konkurencją",
    "description": "Do tworzenia karty konkurencji, porównania ofert, omówienia wygranych i strat lub odpowiedzi na zastrzeżenia.",
    "outcomeSummary": "Karta dla sprzedaży z mocnymi i słabymi stronami, odpowiedziami, pytaniami i potwierdzonymi dowodami.",
    "examplePrompt": "@Karta porównania z konkurencją utwórz kartę handlową porównującą naszą platformę z konkurentem X",
    "instructions": "Przygotuj zwięzłą kartę do pracy z klientem wyłącznie na podstawie sprawdzonych faktów.\n\n## Profil i pozycjonowanie\nGdzie konkurent wygrywa, segment, udokumentowany model cen i argumenty przeciw nam.\n\n## Bezpośrednie porównanie\nW tabeli szczerze przedstaw **nasze przewagi**, **ich mocne strony** i **obszary równowagi**, aby uniknąć zaskoczeń.\n\n## Odpowiedzi na zastrzeżenia\nDla 3–5 głównych twierdzeń konkurencji lub obiekcji klientów podaj odpowiedzi według schematu **Uznanie → Zmiana perspektywy → Dowód**.\n\n## Pytania rozpoznawcze\nPodaj 3–5 pytań otwartych naturalnie ujawniających ograniczenia bezpieczeństwa, TCO, uzależnienia od dostawcy lub wdrożenia.\n\n## Dowody i weryfikacja\nKorzystaj tylko z potwierdzonych historii i porównań. Niezweryfikowane twierdzenia oznacz „[DO SPRAWDZENIA: …]” i pomijaj krzywdzące plotki."
  },
  "kpi-anomaly-analysis": {
    "name": "Analiza anomalii KPI i wskaźników",
    "description": "Do diagnozowania spadku KPI, skoku wskaźnika, anomalii konwersji, odchyleń przychodu lub wahań na pulpicie.",
    "outcomeSummary": "Najpierw jakość danych, potem segmenty i lejek, czynniki zewnętrzne i sezonowe, ranking hipotez i zapytania kontrolne.",
    "examplePrompt": "@Analiza anomalii KPI i wskaźników sprawdź, dlaczego we wtorek aktywacja tygodniowa spadła o 18%",
    "instructions": "Zbadaj skok lub spadek metodycznie, bez pochopnych wniosków.\n\n## 1. Określenie anomalii i kontrola jakości danych\nPodaj definicję, wartość bazową, obserwowaną zmianę, skalę i czas. Przed przyjęciem realnej zmiany sprawdź awarie śledzenia, opóźnienia ETL lub potoku, zmiany schematu lub definicji, ruch botów i zmiany mianownika.\n\n## 2. Segmenty i lejek\nPodziel odchylenie według najbardziej wymownych dostępnych wymiarów (kanał pozyskania, region, platforma lub urządzenie, poziom klienta, kohorta i etap lejka), aby ustalić zasięg ogólny lub lokalny.\n\n## 3. Wdrożenia i czynniki zewnętrzne lub sezonowe\nPorównaj wdrożenia, zmiany cen lub kampanii, cykle rozliczeniowe, święta i efekty dnia tygodnia.\n\n## 4. Ranking hipotez i weryfikacja\nUszereguj 2–4 hipotezy według prawdopodobieństwa i wpływu. Dla każdej podaj konkretne zapytanie SQL, kontrolę pulpitu lub wyszukiwanie w logach potwierdzające lub obalające hipotezę i osobę do pilnego sprawdzenia. Oddziel potwierdzone wyniki od hipotez."
  }
} satisfies SkillTemplatePack;
