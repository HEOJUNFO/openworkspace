import zhCN from "./features.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "chat.catchUp": {
      name: "聊天未讀摘要",
      description: "在由代理程式製作摘要的聊天室中，依讀者要求將未讀訊息傳送給聊天模型，摘要僅供該讀者查看。",
    },
    "chat.dictation": {
      name: "Chat 語音輸入",
      description: "說話時會將音訊傳送給語音模型，轉成訊息文字。",
    },
    "chat.spaceAsync": {
      name: "聊天室代理程式問卷與站立會議",
      description: "聊天室代理程式會摘要匿名問卷的文字回覆及每日站立會議的進度。關閉後，投票與問卷仍可在沒有 AI 的情況下使用。用量計入指派者的代理程式。",
    },
    "chat.spaceSummaries": {
      name: "聊天室代理程式摘要",
      description: "聊天室代理程式會將訊息傳給聊天模型，自動撰寫每日或每週摘要及已解決討論串的結論。用量計入指派者的代理程式。",
    },
    "chat.spaceTodos": {
      name: "聊天室代理程式待辦事項",
      description: "聊天室代理程式會從訊息中辨識承諾，向承諾者提議待確認的待辦事項。用量計入指派者的代理程式。",
    },
    "chat.voiceTranscripts": {
      name: "語音訊息轉錄",
      description: "每則語音訊息送出後，使用語音模型轉成文字，方便閱讀與搜尋。",
    },
  },
  "zh-HK": {
    "chat.catchUp": {
      name: "聊天未讀摘要",
      description: "在由代理製作摘要的聊天室中，按讀者要求將未讀訊息傳送至聊天模型，摘要只供該讀者查看。",
    },
    "chat.dictation": {
      name: "Chat 語音輸入",
      description: "說話時會將音訊傳送至語音模型，轉為訊息文字。",
    },
    "chat.spaceAsync": {
      name: "聊天室代理問卷及站立會議",
      description: "聊天室代理會總結匿名問卷的文字回覆及每日站立會議的進度。關閉後，投票及問卷仍可在沒有 AI 的情況下使用。用量計入委任人的代理。",
    },
    "chat.spaceSummaries": {
      name: "聊天室代理摘要",
      description: "聊天室代理會將訊息傳送至聊天模型，自動撰寫每日或每週摘要及已解決討論串的結論。用量計入委任人的代理。",
    },
    "chat.spaceTodos": {
      name: "聊天室代理待辦事項",
      description: "聊天室代理會從訊息中識別承諾，向承諾人建議待確認的待辦事項。用量計入委任人的代理。",
    },
    "chat.voiceTranscripts": {
      name: "語音訊息轉錄",
      description: "每則語音訊息發送後，使用語音模型轉為文字，方便閱讀及搜尋。",
    },
  },
  "ja-JP": {
    "chat.catchUp": {
      name: "チャットの未読メッセージの要約",
      description: "エージェントが要約を作成するスペースでは、依頼者の未読メッセージをチャットモデルに送り、本人だけに要約を表示します。",
    },
    "chat.dictation": {
      name: "チャットの音声入力",
      description: "話している間に音声を音声モデルに送信し、メッセージのテキストに変換します。",
    },
    "chat.spaceAsync": {
      name: "スペース エージェントのアンケートと朝会",
      description: "スペースのエージェントが匿名アンケートの記述回答と毎日の朝会の報告を要約します。オフでも投票とアンケートは AI なしで利用できます。使用量は任命者のエージェントに計上されます。",
    },
    "chat.spaceSummaries": {
      name: "スペース エージェントの要約",
      description: "スペースのメッセージをチャットモデルに送り、エージェントが日次または週次の要約と解決済みスレッドの結論を自動作成します。使用量は任命者のエージェントに計上されます。",
    },
    "chat.spaceTodos": {
      name: "スペース エージェントの ToDo",
      description: "スペースのエージェントがメッセージから約束を見つけ、本人に確認待ちの ToDo を提案します。使用量は任命者のエージェントに計上されます。",
    },
    "chat.voiceTranscripts": {
      name: "音声メッセージの文字起こし",
      description: "送信された音声メッセージを毎回音声モデルで文字に起こし、閲覧や検索ができるようにします。",
    },
  },
  "ko-KR": {
    "chat.catchUp": {
      name: "채팅의 읽지 않은 메시지 요약",
      description: "에이전트가 요약을 제공하는 스페이스에서 사용자가 요청하면 읽지 않은 메시지를 채팅 모델에 보내 요청한 사람에게만 요약을 표시합니다.",
    },
    "chat.dictation": {
      name: "채팅 음성 입력",
      description: "말하는 동안 오디오를 음성 모델로 보내 메시지 텍스트로 변환합니다.",
    },
    "chat.spaceAsync": {
      name: "스페이스 에이전트 설문조사 및 스탠드업",
      description: "스페이스 에이전트가 익명 설문의 서술형 답변과 일일 스탠드업의 진행 상황을 요약합니다. 꺼도 투표와 설문은 AI 없이 작동합니다. 사용량은 지정한 사람의 에이전트에 합산됩니다.",
    },
    "chat.spaceSummaries": {
      name: "스페이스 에이전트 요약",
      description: "스페이스 에이전트가 메시지를 채팅 모델에 보내 일간 또는 주간 요약과 해결된 대화목록의 결론을 자동 작성합니다. 사용량은 지정한 사람의 에이전트에 합산됩니다.",
    },
    "chat.spaceTodos": {
      name: "스페이스 에이전트 할 일",
      description: "스페이스 에이전트가 메시지에서 약속을 찾아 당사자가 확인할 수 있도록 할 일을 제안합니다. 사용량은 지정한 사람의 에이전트에 합산됩니다.",
    },
    "chat.voiceTranscripts": {
      name: "음성 메시지 텍스트 변환",
      description: "음성 메시지가 전송될 때마다 음성 모델로 텍스트로 변환하여 읽고 검색할 수 있게 합니다.",
    },
  },
  "fr-FR": {
    "chat.catchUp": {
      name: "Résumé des messages non lus dans Chat",
      description: "Dans un espace où l’agent crée des résumés, envoie à la demande du lecteur ses messages non lus à un modèle de discussion pour en faire un résumé visible de lui seul.",
    },
    "chat.dictation": {
      name: "Saisie vocale dans Chat",
      description: "Envoie l’audio à un modèle vocal pendant la dictée pour convertir la parole en texte dans le message.",
    },
    "chat.spaceAsync": {
      name: "Enquêtes et points quotidiens de l’agent de l’espace",
      description: "L’agent de l’espace résume les réponses écrites anonymes et les points quotidiens. Si cette option est désactivée, les votes et enquêtes fonctionnent sans IA. L’usage est imputé à l’agent de la personne qui l’a désigné.",
    },
    "chat.spaceSummaries": {
      name: "Résumés de l’agent de l’espace",
      description: "L’agent de l’espace envoie les messages à un modèle de discussion pour rédiger automatiquement des résumés quotidiens ou hebdomadaires et les conclusions des fils résolus. L’usage est imputé à l’agent de la personne qui l’a désigné.",
    },
    "chat.spaceTodos": {
      name: "Tâches de l’agent de l’espace",
      description: "L’agent de l’espace repère les engagements dans les messages et propose aux personnes concernées des tâches à confirmer. L’usage est imputé à l’agent de la personne qui l’a désigné.",
    },
    "chat.voiceTranscripts": {
      name: "Transcription des messages vocaux",
      description: "Après chaque envoi, un modèle vocal transcrit le message pour permettre sa lecture et sa recherche.",
    },
  },
  "de-DE": {
    "chat.catchUp": {
      name: "Ungelesene Chatnachrichten zusammenfassen",
      description: "In Bereichen mit Zusammenfassungen durch einen Agenten werden ungelesene Nachrichten auf Wunsch an ein Chatmodell gesendet. Nur die anfragende Person sieht die Zusammenfassung.",
    },
    "chat.dictation": {
      name: "Spracheingabe im Chat",
      description: "Sendet das Audio während des Sprechens an ein Spracherkennungsmodell, das den Nachrichtentext erstellt.",
    },
    "chat.spaceAsync": {
      name: "Umfragen und Stand-ups des Bereichsagenten",
      description: "Der Bereichsagent fasst anonyme schriftliche Antworten und tägliche Stand-up-Berichte zusammen. Bei deaktivierter Funktion laufen Abstimmungen und Umfragen ohne KI. Die Nutzung zählt für den Agenten der Person, die ihn eingesetzt hat.",
    },
    "chat.spaceSummaries": {
      name: "Zusammenfassungen des Bereichsagenten",
      description: "Der Bereichsagent sendet Nachrichten an ein Chatmodell, um automatisch Tages- oder Wochenberichte und Ergebnisse erledigter Diskussionen zu erstellen. Die Nutzung zählt für den Agenten der Person, die ihn eingesetzt hat.",
    },
    "chat.spaceTodos": {
      name: "Aufgaben des Bereichsagenten",
      description: "Der Bereichsagent erkennt Zusagen in Nachrichten und schlägt den Beteiligten Aufgaben zur Bestätigung vor. Die Nutzung zählt für den Agenten der Person, die ihn eingesetzt hat.",
    },
    "chat.voiceTranscripts": {
      name: "Transkripte von Sprachnachrichten",
      description: "Ein Spracherkennungsmodell transkribiert jede Sprachnachricht nach dem Senden, damit sie gelesen und durchsucht werden kann.",
    },
  },
  "es-ES": {
    "chat.catchUp": {
      name: "Resumen de mensajes sin leer en Chat",
      description: "En los espacios donde el agente crea resúmenes, envía los mensajes sin leer a un modelo de chat a petición del lector y solo le muestra a él el resumen.",
    },
    "chat.dictation": {
      name: "Entrada de voz en Chat",
      description: "Envía el audio a un modelo de voz mientras la persona habla para convertir lo que dice en el texto del mensaje.",
    },
    "chat.spaceAsync": {
      name: "Encuestas y reuniones rápidas del agente del espacio",
      description: "El agente del espacio resume las respuestas escritas anónimas y las novedades de las reuniones diarias. Si se desactiva, las votaciones y encuestas funcionan sin IA. El uso se atribuye al agente de quien lo designó.",
    },
    "chat.spaceSummaries": {
      name: "Resúmenes del agente del espacio",
      description: "El agente del espacio envía los mensajes a un modelo de chat y redacta automáticamente resúmenes diarios o semanales y conclusiones de hilos resueltos. El uso se atribuye al agente de quien lo designó.",
    },
    "chat.spaceTodos": {
      name: "Tareas del agente del espacio",
      description: "El agente del espacio detecta compromisos en los mensajes y propone tareas a los responsables para que las confirmen. El uso se atribuye al agente de quien lo designó.",
    },
    "chat.voiceTranscripts": {
      name: "Transcripciones de mensajes de voz",
      description: "Transcribe cada mensaje de voz tras el envío con un modelo de voz para que se pueda leer y buscar.",
    },
  },
  "ca-ES": {
    "chat.catchUp": {
      name: "Resum de missatges no llegits al xat",
      description: "Als espais on l’agent crea resums, envia els missatges no llegits a un model de xat quan el lector ho demana i només li mostra el resum a ell.",
    },
    "chat.dictation": {
      name: "Entrada de veu al xat",
      description: "Envia l’àudio a un model de veu mentre la persona parla per convertir el que diu en el text del missatge.",
    },
    "chat.spaceAsync": {
      name: "Enquestes i reunions breus de l’agent de l’espai",
      description: "L’agent de l’espai resumeix les respostes escrites anònimes i les novetats de les reunions diàries. Si es desactiva, les votacions i enquestes funcionen sense IA. L’ús s’imputa a l’agent de qui l’ha designat.",
    },
    "chat.spaceSummaries": {
      name: "Resums de l’agent de l’espai",
      description: "L’agent de l’espai envia els missatges a un model de xat per redactar automàticament resums diaris o setmanals i conclusions de fils resolts. L’ús s’imputa a l’agent de qui l’ha designat.",
    },
    "chat.spaceTodos": {
      name: "Tasques de l’agent de l’espai",
      description: "L’agent de l’espai detecta compromisos als missatges i proposa tasques als responsables perquè les confirmin. L’ús s’imputa a l’agent de qui l’ha designat.",
    },
    "chat.voiceTranscripts": {
      name: "Transcripcions de missatges de veu",
      description: "Transcriu cada missatge de veu després de l’enviament amb un model de veu perquè es pugui llegir i cercar.",
    },
  },
  "it-IT": {
    "chat.catchUp": {
      name: "Riepilogo dei messaggi non letti in Chat",
      description: "Negli spazi in cui l’agente crea riepiloghi, invia su richiesta i messaggi non letti a un modello di chat e mostra il riepilogo solo a chi lo ha chiesto.",
    },
    "chat.dictation": {
      name: "Digitazione vocale in Chat",
      description: "Invia l’audio a un modello vocale durante la dettatura per convertirlo nel testo del messaggio.",
    },
    "chat.spaceAsync": {
      name: "Sondaggi e riunioni rapide dell’agente dello spazio",
      description: "L’agente dello spazio riassume le risposte scritte anonime e gli aggiornamenti delle riunioni giornaliere. Se disattivato, votazioni e sondaggi funzionano senza IA. L’utilizzo è attribuito all’agente di chi l’ha nominato.",
    },
    "chat.spaceSummaries": {
      name: "Riepiloghi dell’agente dello spazio",
      description: "L’agente dello spazio invia i messaggi a un modello di chat per creare automaticamente riepiloghi giornalieri o settimanali e conclusioni delle discussioni risolte. L’utilizzo è attribuito all’agente di chi l’ha nominato.",
    },
    "chat.spaceTodos": {
      name: "Attività dell’agente dello spazio",
      description: "L’agente dello spazio rileva gli impegni nei messaggi e propone attività da confermare ai responsabili. L’utilizzo è attribuito all’agente di chi l’ha nominato.",
    },
    "chat.voiceTranscripts": {
      name: "Trascrizioni dei messaggi vocali",
      description: "Dopo l’invio, un modello vocale trascrive ogni messaggio audio per renderlo leggibile e ricercabile.",
    },
  },
  "pt-BR": {
    "chat.catchUp": {
      name: "Resumo de mensagens não lidas no Chat",
      description: "Nos espaços em que o agente cria resumos, envia as mensagens não lidas a um modelo de chat a pedido do leitor e mostra o resumo apenas a ele.",
    },
    "chat.dictation": {
      name: "Digitação por voz no Chat",
      description: "Envia o áudio a um modelo de voz enquanto a pessoa fala para converter a fala no texto da mensagem.",
    },
    "chat.spaceAsync": {
      name: "Pesquisas e reuniões rápidas do agente do espaço",
      description: "O agente do espaço resume as respostas anônimas por escrito e as atualizações das reuniões diárias. Quando desativado, votações e pesquisas funcionam sem IA. O uso é atribuído ao agente de quem o designou.",
    },
    "chat.spaceSummaries": {
      name: "Resumos do agente do espaço",
      description: "O agente do espaço envia mensagens a um modelo de chat e gera automaticamente resumos diários ou semanais e conclusões de conversas resolvidas. O uso é atribuído ao agente de quem o designou.",
    },
    "chat.spaceTodos": {
      name: "Tarefas do agente do espaço",
      description: "O agente do espaço identifica compromissos nas mensagens e sugere tarefas para os responsáveis confirmarem. O uso é atribuído ao agente de quem o designou.",
    },
    "chat.voiceTranscripts": {
      name: "Transcrições de mensagens de voz",
      description: "Usa um modelo de voz para transcrever cada mensagem de voz após o envio, permitindo a leitura e a pesquisa.",
    },
  },
  "ru-RU": {
    "chat.catchUp": {
      name: "Сводка непрочитанных сообщений в чате",
      description: "В пространствах, где агент создаёт сводки, по запросу отправляет непрочитанные сообщения модели чата и показывает сводку только автору запроса.",
    },
    "chat.dictation": {
      name: "Голосовой ввод в чате",
      description: "Во время диктовки отправляет звук речевой модели, которая преобразует речь в текст сообщения.",
    },
    "chat.spaceAsync": {
      name: "Опросы и планёрки агента пространства",
      description: "Агент пространства обобщает анонимные письменные ответы и отчёты ежедневных планёрок. При отключении голосования и опросы работают без ИИ. Расход учитывается у агента назначившего его пользователя.",
    },
    "chat.spaceSummaries": {
      name: "Сводки агента пространства",
      description: "Агент пространства отправляет сообщения модели чата и автоматически составляет ежедневные или еженедельные сводки и итоги закрытых обсуждений. Расход учитывается у агента назначившего его пользователя.",
    },
    "chat.spaceTodos": {
      name: "Задачи агента пространства",
      description: "Агент пространства находит обещания в сообщениях и предлагает авторам подтвердить соответствующие задачи. Расход учитывается у агента назначившего его пользователя.",
    },
    "chat.voiceTranscripts": {
      name: "Расшифровка голосовых сообщений",
      description: "После отправки каждого голосового сообщения речевая модель преобразует его в текст, доступный для чтения и поиска.",
    },
  },
  "pl-PL": {
    "chat.catchUp": {
      name: "Podsumowanie nieprzeczytanych wiadomości na czacie",
      description: "W pokojach, w których agent tworzy podsumowania, na prośbę czytelnika wysyła nieprzeczytane wiadomości do modelu czatu i pokazuje podsumowanie tylko tej osobie.",
    },
    "chat.dictation": {
      name: "Wprowadzanie głosowe na czacie",
      description: "Podczas dyktowania przesyła dźwięk do modelu mowy, który zamienia wypowiedź na tekst wiadomości.",
    },
    "chat.spaceAsync": {
      name: "Ankiety i krótkie odprawy agenta pokoju",
      description: "Agent pokoju podsumowuje anonimowe odpowiedzi pisemne i aktualizacje z codziennych odpraw. Po wyłączeniu głosowania i ankiety działają bez AI. Zużycie przypisuje się agentowi osoby, która go wyznaczyła.",
    },
    "chat.spaceSummaries": {
      name: "Podsumowania agenta pokoju",
      description: "Agent pokoju wysyła wiadomości do modelu czatu i automatycznie tworzy podsumowania dzienne lub tygodniowe oraz wnioski z rozwiązanych wątków. Zużycie przypisuje się agentowi osoby, która go wyznaczyła.",
    },
    "chat.spaceTodos": {
      name: "Zadania agenta pokoju",
      description: "Agent pokoju wykrywa zobowiązania w wiadomościach i proponuje odpowiedzialnym osobom zadania do potwierdzenia. Zużycie przypisuje się agentowi osoby, która go wyznaczyła.",
    },
    "chat.voiceTranscripts": {
      name: "Transkrypcje wiadomości głosowych",
      description: "Po wysłaniu każdej wiadomości głosowej model mowy zamienia ją na tekst, który można czytać i wyszukiwać.",
    },
  },
  "sk-SK": {
    "chat.catchUp": {
      name: "Súhrn neprečítaných správ v čete",
      description: "V priestoroch, kde agent vytvára súhrny, na požiadanie odošle neprečítané správy modelu četu a súhrn zobrazí iba žiadateľovi.",
    },
    "chat.dictation": {
      name: "Hlasové zadávanie v čete",
      description: "Počas diktovania odosiela zvuk rečovému modelu, ktorý ho prevedie na text správy.",
    },
    "chat.spaceAsync": {
      name: "Prieskumy a krátke porady agenta priestoru",
      description: "Agent priestoru sumarizuje anonymné písomné odpovede a správy z denných porád. Po vypnutí fungujú hlasovania a prieskumy bez AI. Využitie sa započítava agentovi osoby, ktorá ho poverila.",
    },
    "chat.spaceSummaries": {
      name: "Súhrny agenta priestoru",
      description: "Agent priestoru posiela správy modelu četu a automaticky vytvára denné alebo týždenné súhrny a závery vyriešených vlákien. Využitie sa započítava agentovi osoby, ktorá ho poverila.",
    },
    "chat.spaceTodos": {
      name: "Úlohy agenta priestoru",
      description: "Agent priestoru rozpozná záväzky v správach a navrhne zodpovedným osobám úlohy na potvrdenie. Využitie sa započítava agentovi osoby, ktorá ho poverila.",
    },
    "chat.voiceTranscripts": {
      name: "Prepis hlasových správ",
      description: "Po odoslaní každej hlasovej správy ju rečový model prepíše na text, ktorý možno čítať aj vyhľadať.",
    },
  },
  "id-ID": {
    "chat.catchUp": {
      name: "Ringkasan pesan yang belum dibaca di Chat",
      description: "Di ruang tempat agen membuat ringkasan, pesan yang belum dibaca dikirim ke model chat atas permintaan pembaca. Hanya pembaca itu yang melihat ringkasannya.",
    },
    "chat.dictation": {
      name: "Input suara di Chat",
      description: "Mengirim audio ke model ucapan saat pengguna berbicara untuk mengubah ucapan menjadi teks pesan.",
    },
    "chat.spaceAsync": {
      name: "Survei dan rapat singkat agen ruang",
      description: "Agen ruang merangkum jawaban survei tertulis anonim dan kabar rapat singkat harian. Jika dinonaktifkan, jajak pendapat dan survei tetap berfungsi tanpa AI. Penggunaan dihitung pada agen orang yang menunjuknya.",
    },
    "chat.spaceSummaries": {
      name: "Ringkasan agen ruang",
      description: "Agen ruang mengirim pesan ke model chat untuk otomatis menyusun ringkasan harian atau mingguan dan kesimpulan rangkaian percakapan yang selesai. Penggunaan dihitung pada agen orang yang menunjuknya.",
    },
    "chat.spaceTodos": {
      name: "Tugas agen ruang",
      description: "Agen ruang mengenali komitmen dalam pesan dan mengusulkan tugas untuk dikonfirmasi oleh penanggung jawabnya. Penggunaan dihitung pada agen orang yang menunjuknya.",
    },
    "chat.voiceTranscripts": {
      name: "Transkrip pesan suara",
      description: "Model ucapan mentranskripsikan setiap pesan suara setelah dikirim agar dapat dibaca dan dicari.",
    },
  },
  "vi-VN": {
    "chat.catchUp": {
      name: "Tóm tắt tin nhắn chưa đọc trong Chat",
      description: "Trong không gian có tác nhân tạo bản tóm tắt, khi người đọc yêu cầu, các tin nhắn chưa đọc sẽ được gửi đến mô hình trò chuyện để tạo bản tóm tắt chỉ người đó xem được.",
    },
    "chat.dictation": {
      name: "Nhập bằng giọng nói trong Chat",
      description: "Gửi âm thanh đến mô hình giọng nói trong khi người dùng nói để chuyển lời nói thành nội dung tin nhắn.",
    },
    "chat.spaceAsync": {
      name: "Khảo sát và họp nhanh của tác nhân không gian",
      description: "Tác nhân của không gian tóm tắt câu trả lời khảo sát ẩn danh dạng văn bản và cập nhật từ cuộc họp nhanh hằng ngày. Khi tắt, bình chọn và khảo sát vẫn hoạt động mà không cần AI. Mức sử dụng được tính cho tác nhân của người chỉ định.",
    },
    "chat.spaceSummaries": {
      name: "Bản tóm tắt của tác nhân không gian",
      description: "Tác nhân của không gian gửi tin nhắn đến mô hình trò chuyện để tự động viết bản tin hằng ngày hoặc hằng tuần và kết luận cho các chuỗi đã giải quyết. Mức sử dụng được tính cho tác nhân của người chỉ định.",
    },
    "chat.spaceTodos": {
      name: "Việc cần làm của tác nhân không gian",
      description: "Tác nhân của không gian nhận biết cam kết trong tin nhắn và đề xuất việc cần làm để người cam kết xác nhận. Mức sử dụng được tính cho tác nhân của người chỉ định.",
    },
    "chat.voiceTranscripts": {
      name: "Bản chép lời tin nhắn thoại",
      description: "Dùng mô hình giọng nói để chép lại mỗi tin nhắn thoại sau khi gửi, giúp người nhận đọc và tìm kiếm.",
    },
  },
  "ar-SA": {
    "chat.catchUp": {
      name: "ملخص الرسائل غير المقروءة في الدردشة",
      description: "في المساحات التي يُعدّ فيها الوكيل ملخصات، يرسل الرسائل غير المقروءة إلى نموذج محادثة بناءً على طلب القارئ ويعرض الملخص له وحده.",
    },
    "chat.dictation": {
      name: "الإدخال الصوتي في الدردشة",
      description: "يرسل الصوت إلى نموذج صوتي أثناء التحدث لتحويل الكلام إلى نص الرسالة.",
    },
    "chat.spaceAsync": {
      name: "استبيانات وكيل المساحة واجتماعاته الموجزة",
      description: "يلخّص وكيل المساحة الإجابات الكتابية المجهولة على الاستبيانات ومستجدات الاجتماعات اليومية الموجزة. عند تعطيله تظل التصويتات والاستبيانات متاحة دون ذكاء اصطناعي. يُحتسب الاستخدام على وكيل الشخص الذي عيّنه.",
    },
    "chat.spaceSummaries": {
      name: "ملخصات وكيل المساحة",
      description: "يرسل وكيل المساحة الرسائل إلى نموذج محادثة لإعداد ملخصات يومية أو أسبوعية وخلاصات للنقاشات المحسومة تلقائيًا. يُحتسب الاستخدام على وكيل الشخص الذي عيّنه.",
    },
    "chat.spaceTodos": {
      name: "مهام وكيل المساحة",
      description: "يرصد وكيل المساحة الالتزامات في الرسائل ويقترح مهام على أصحابها لتأكيدها. يُحتسب الاستخدام على وكيل الشخص الذي عيّنه.",
    },
    "chat.voiceTranscripts": {
      name: "نصوص الرسائل الصوتية",
      description: "يحوّل نموذج صوتي كل رسالة صوتية بعد إرسالها إلى نص يمكن قراءته والبحث فيه.",
    },
  },
  "fa-IR": {
    "chat.catchUp": {
      name: "خلاصهٔ پیام‌های خوانده‌نشده در گفتگو",
      description: "در فضاهایی که عامل خلاصه تهیه می‌کند، به درخواست خواننده پیام‌های خوانده‌نشده را به مدل گفتگو می‌فرستد و خلاصه را فقط به همان فرد نشان می‌دهد.",
    },
    "chat.dictation": {
      name: "ورودی صوتی در گفتگو",
      description: "هنگام صحبت، صدا را برای تبدیل گفتار به متن پیام به مدل گفتار می‌فرستد.",
    },
    "chat.spaceAsync": {
      name: "نظرسنجی‌ها و جلسات کوتاه عامل فضا",
      description: "عامل فضا پاسخ‌های نوشتاری ناشناس نظرسنجی و گزارش‌های جلسات کوتاه روزانه را خلاصه می‌کند. با خاموش کردن آن، رأی‌گیری و نظرسنجی بدون هوش مصنوعی کار می‌کنند. میزان مصرف به حساب عامل شخصی که آن را تعیین کرده منظور می‌شود.",
    },
    "chat.spaceSummaries": {
      name: "خلاصه‌های عامل فضا",
      description: "عامل فضا پیام‌ها را به مدل گفتگو می‌فرستد و خودکار خلاصه‌های روزانه یا هفتگی و نتیجهٔ رشته‌های حل‌شده را می‌نویسد. میزان مصرف به حساب عامل شخصی که آن را تعیین کرده منظور می‌شود.",
    },
    "chat.spaceTodos": {
      name: "کارهای عامل فضا",
      description: "عامل فضا تعهدها را در پیام‌ها تشخیص می‌دهد و کارهایی را برای تأیید به افراد متعهد پیشنهاد می‌کند. میزان مصرف به حساب عامل شخصی که آن را تعیین کرده منظور می‌شود.",
    },
    "chat.voiceTranscripts": {
      name: "رونویسی پیام‌های صوتی",
      description: "مدل گفتار هر پیام صوتی را پس از ارسال به متنی قابل خواندن و جستجو تبدیل می‌کند.",
    },
  },
} satisfies Record<string, typeof zhCN>;
