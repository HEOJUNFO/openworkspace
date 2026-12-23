import zhCN from "./features.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "meet.liveInterpretation": {
      name: "語音直接翻譯",
      description: "主持代理程式聆聽時，將發言者音訊傳送給所選模型以提供私人語音口譯。請保留字幕翻譯與語音口譯作為備用。",
    },
    "meet.agentLive": {
      name: "會議即時語音問答",
      description: "主持代理程式自我介紹後，將向它公開提問的單輪麥克風音訊傳送給所選模型，取得語音回答。請保留一般主持代理程式語音設定以備用。",
    },
    "meet.agentSpeech": {
      name: "會議主持代理程式語音",
      description: "使用所選語音模型合成主持代理程式的回覆，並在通話中播放。",
    },
    "meet.captionTranslation": {
      name: "會議字幕翻譯",
      description: "參與者要求字幕翻譯或語音口譯時，會將字幕文字傳送給所選翻譯工具。即時字幕需另設語音辨識模型。",
    },
    "meet.interpretation": {
      name: "會議語音口譯",
      description: "將翻譯後的會議字幕合成語音，僅供啟用語音口譯的參與者個別聆聽。",
    },
  },
  "zh-HK": {
    "meet.liveInterpretation": {
      name: "語音直接翻譯",
      description: "主持代理聆聽期間，將發言者的音訊傳送至所選模型以提供私人傳譯。請保留字幕翻譯及語音傳譯作為後備。",
    },
    "meet.agentLive": {
      name: "會議即時語音問答",
      description: "主持代理自我介紹後，將向它公開提問的單輪咪高峰音訊傳送至所選模型，以取得語音回答。請保留一般主持代理語音設定作後備。",
    },
    "meet.agentSpeech": {
      name: "會議主持代理語音",
      description: "使用所選語音模型合成主持代理的回覆，並在通話中播放。",
    },
    "meet.captionTranslation": {
      name: "會議字幕翻譯",
      description: "參加者要求字幕翻譯或語音傳譯時，會將字幕文字傳送至所選翻譯工具。即時字幕須另設語音識別模型。",
    },
    "meet.interpretation": {
      name: "會議語音傳譯",
      description: "將翻譯後的會議字幕合成語音，只供啟用語音傳譯的參加者個別收聽。",
    },
  },
  "ja-JP": {
    "meet.liveInterpretation": {
      name: "音声の直接翻訳",
      description: "司会エージェントの聞き取り中に発言者の音声を選択したモデルへ送り、個別に通訳します。予備として字幕翻訳と音声通訳も有効にしてください。",
    },
    "meet.agentLive": {
      name: "会議中の音声での質疑応答",
      description: "司会エージェントの自己紹介後、全員の前でエージェントに向けられた発言 1 回分のマイク音声を選択したモデルに送り、音声で回答します。予備として通常の司会エージェント音声も設定してください。",
    },
    "meet.agentSpeech": {
      name: "会議の司会エージェントの音声",
      description: "選択した音声モデルで司会エージェントの回答を読み上げ、通話内で再生します。",
    },
    "meet.captionTranslation": {
      name: "会議の字幕翻訳",
      description: "参加者が字幕翻訳や音声通訳を希望すると、字幕テキストを選択した翻訳ツールに送ります。リアルタイム字幕には別途音声認識モデルが必要です。",
    },
    "meet.interpretation": {
      name: "会議の音声通訳",
      description: "翻訳済みの会議字幕を音声に変換し、通訳を有効にした参加者だけに個別に再生します。",
    },
  },
  "ko-KR": {
    "meet.liveInterpretation": {
      name: "음성 직접 번역",
      description: "진행 에이전트가 듣는 동안 발언자의 오디오를 선택한 모델에 보내 개인 통역을 제공합니다. 예비용으로 자막 번역과 음성 통역을 켜 두세요.",
    },
    "meet.agentLive": {
      name: "회의 실시간 음성 질의응답",
      description: "진행 에이전트가 소개를 마치면 모두에게 공개된 질문 한 차례의 마이크 오디오를 선택한 모델에 보내 음성 답변을 받습니다. 예비용으로 일반 진행 에이전트 음성 설정을 유지하세요.",
    },
    "meet.agentSpeech": {
      name: "회의 진행 에이전트 음성",
      description: "선택한 음성 모델로 진행 에이전트의 답변을 합성해 통화에서 재생합니다.",
    },
    "meet.captionTranslation": {
      name: "회의 자막 번역",
      description: "참여자가 자막 번역 또는 음성 통역을 요청하면 자막 텍스트를 선택한 번역기에 보냅니다. 실시간 자막에는 별도의 음성 인식 모델이 필요합니다.",
    },
    "meet.interpretation": {
      name: "회의 음성 통역",
      description: "번역된 회의 자막을 음성으로 합성해 음성 통역을 켠 참여자에게만 개별 재생합니다.",
    },
  },
  "fr-FR": {
    "meet.liveInterpretation": {
      name: "Traduction vocale directe",
      description: "Lorsque l’agent animateur écoute, envoie la voix de l’intervenant au modèle choisi pour une interprétation privée. Gardez les sous-titres traduits et l’interprétation vocale activés en secours.",
    },
    "meet.agentLive": {
      name: "Questions-réponses vocales en réunion",
      description: "Après la présentation de l’agent animateur, envoie au modèle choisi l’audio d’une intervention publique qui lui est adressée pour obtenir une réponse vocale. Gardez sa voix habituelle configurée en secours.",
    },
    "meet.agentSpeech": {
      name: "Voix de l’agent animateur",
      description: "Synthétise les réponses de l’agent animateur dans l’appel avec le modèle vocal choisi.",
    },
    "meet.captionTranslation": {
      name: "Traduction des sous-titres de réunion",
      description: "Envoie le texte des sous-titres au traducteur choisi à la demande d’un participant pour la traduction ou l’interprétation vocale. Les sous-titres en direct nécessitent un modèle de reconnaissance vocale distinct.",
    },
    "meet.interpretation": {
      name: "Interprétation vocale en réunion",
      description: "Synthétise les sous-titres traduits en audio privé pour chaque participant ayant activé l’interprétation.",
    },
  },
  "de-DE": {
    "meet.liveInterpretation": {
      name: "Direkte Sprachübersetzung",
      description: "Während der Moderationsagent zuhört, wird der Ton des Sprechers zum persönlichen Dolmetschen an das gewählte Modell gesendet. Lassen Sie übersetzte Untertitel und Sprachdolmetschen als Ersatz aktiviert.",
    },
    "meet.agentLive": {
      name: "Fragen und Antworten per Sprache im Meeting",
      description: "Nach der Vorstellung des Moderationsagenten wird ein öffentlicher, an ihn gerichteter Mikrofonbeitrag zur mündlichen Antwort an das gewählte Modell gesendet. Lassen Sie die normale Agentenstimme als Ersatz eingerichtet.",
    },
    "meet.agentSpeech": {
      name: "Stimme des Moderationsagenten",
      description: "Gibt die Antworten des Moderationsagenten im Anruf mit dem gewählten Sprachsynthesemodell wieder.",
    },
    "meet.captionTranslation": {
      name: "Übersetzung von Besprechungsuntertiteln",
      description: "Sendet auf Wunsch eines Teilnehmers den Untertiteltext zur Übersetzung oder zum Dolmetschen an den gewählten Übersetzer. Live-Untertitel erfordern ein eigenes Spracherkennungsmodell.",
    },
    "meet.interpretation": {
      name: "Dolmetschen in Besprechungen",
      description: "Liest übersetzte Untertitel nur den Teilnehmenden vor, die das Dolmetschen aktiviert haben, jeweils privat.",
    },
  },
  "es-ES": {
    "meet.liveInterpretation": {
      name: "Traducción directa de voz",
      description: "Cuando el agente anfitrión escucha, envía el audio del hablante al modelo para una interpretación privada. Mantén activados los subtítulos traducidos y la interpretación oral como alternativa.",
    },
    "meet.agentLive": {
      name: "Preguntas y respuestas por voz en reuniones",
      description: "Tras la presentación del agente anfitrión, envía al modelo el audio de una intervención pública dirigida a él para obtener una respuesta de voz. Conserva la voz habitual del agente como alternativa.",
    },
    "meet.agentSpeech": {
      name: "Voz del agente anfitrión",
      description: "Sintetiza las respuestas del agente anfitrión en la llamada con el modelo de voz elegido.",
    },
    "meet.captionTranslation": {
      name: "Traducción de subtítulos de reuniones",
      description: "Envía los subtítulos al traductor elegido cuando un participante solicita su traducción o interpretación oral. Los subtítulos en directo requieren otro modelo de reconocimiento de voz.",
    },
    "meet.interpretation": {
      name: "Interpretación oral de reuniones",
      description: "Convierte los subtítulos traducidos en audio privado para quienes activan la interpretación oral.",
    },
  },
  "ca-ES": {
    "meet.liveInterpretation": {
      name: "Traducció directa de veu",
      description: "Quan l’agent amfitrió escolta, envia l’àudio de qui parla al model per a una interpretació privada. Mantén activats els subtítols traduïts i la interpretació oral com a alternativa.",
    },
    "meet.agentLive": {
      name: "Preguntes i respostes de veu en reunions",
      description: "Després de la presentació de l’agent amfitrió, envia al model l’àudio d’una intervenció pública adreçada a ell per obtenir una resposta de veu. Mantén configurada la veu habitual de l’agent com a alternativa.",
    },
    "meet.agentSpeech": {
      name: "Veu de l’agent amfitrió",
      description: "Sintetitza les respostes de l’agent amfitrió a la trucada amb el model de veu triat.",
    },
    "meet.captionTranslation": {
      name: "Traducció de subtítols de reunions",
      description: "Envia els subtítols al traductor triat quan un participant demana traducció o interpretació oral. Els subtítols en directe necessiten un altre model de reconeixement de veu.",
    },
    "meet.interpretation": {
      name: "Interpretació oral de reunions",
      description: "Converteix els subtítols traduïts en àudio privat per a qui activa la interpretació oral.",
    },
  },
  "it-IT": {
    "meet.liveInterpretation": {
      name: "Traduzione vocale diretta",
      description: "Quando l’agente moderatore ascolta, invia l’audio di chi parla al modello per l’interpretazione privata. Lascia attivi i sottotitoli tradotti e l’interpretazione vocale come riserva.",
    },
    "meet.agentLive": {
      name: "Domande e risposte vocali in riunione",
      description: "Dopo la presentazione dell’agente moderatore, invia al modello l’audio di un intervento pubblico rivolto all’agente per ricevere una risposta vocale. Mantieni configurata la voce abituale dell’agente come riserva.",
    },
    "meet.agentSpeech": {
      name: "Voce dell’agente moderatore",
      description: "Sintetizza le risposte vocali dell’agente moderatore nella chiamata con il modello vocale scelto.",
    },
    "meet.captionTranslation": {
      name: "Traduzione dei sottotitoli delle riunioni",
      description: "Invia i sottotitoli al traduttore scelto quando un partecipante richiede la traduzione o l’interpretazione vocale. I sottotitoli in tempo reale richiedono un modello di riconoscimento vocale separato.",
    },
    "meet.interpretation": {
      name: "Interpretazione vocale nelle riunioni",
      description: "Converte i sottotitoli tradotti in audio privato per chi attiva l’interpretazione vocale.",
    },
  },
  "pt-BR": {
    "meet.liveInterpretation": {
      name: "Tradução direta de fala",
      description: "Quando o agente anfitrião está ouvindo, envia o áudio de quem fala ao modelo para interpretação privada. Mantenha as legendas traduzidas e a interpretação por voz ativas como alternativa.",
    },
    "meet.agentLive": {
      name: "Perguntas e respostas por voz em reuniões",
      description: "Após a apresentação do agente anfitrião, envia ao modelo o áudio de uma fala pública dirigida ao agente para receber uma resposta de voz. Mantenha a voz habitual do agente como alternativa.",
    },
    "meet.agentSpeech": {
      name: "Voz do agente anfitrião",
      description: "Sintetiza as respostas do agente anfitrião na chamada com o modelo de voz escolhido.",
    },
    "meet.captionTranslation": {
      name: "Tradução de legendas de reuniões",
      description: "Envia as legendas ao tradutor escolhido quando um participante pede tradução ou interpretação por voz. As legendas ao vivo exigem um modelo de reconhecimento de fala separado.",
    },
    "meet.interpretation": {
      name: "Interpretação por voz em reuniões",
      description: "Converte as legendas traduzidas em áudio privado para quem ativa a interpretação por voz.",
    },
  },
  "ru-RU": {
    "meet.liveInterpretation": {
      name: "Прямой перевод речи",
      description: "Пока агент-ведущий слушает, отправляет речь выбранной модели для индивидуального перевода. Оставьте перевод субтитров и голосовой перевод включёнными на случай сбоя.",
    },
    "meet.agentLive": {
      name: "Голосовые вопросы и ответы на встрече",
      description: "После представления агента-ведущего отправляет выбранной модели звук одной публичной реплики в его адрес для голосового ответа. Сохраните обычный голос агента как запасной.",
    },
    "meet.agentSpeech": {
      name: "Голос агента-ведущего",
      description: "Озвучивает ответы агента-ведущего в звонке с помощью выбранной речевой модели.",
    },
    "meet.captionTranslation": {
      name: "Перевод субтитров встречи",
      description: "Отправляет текст субтитров выбранному переводчику, когда участник запрашивает перевод субтитров или устный перевод. Для субтитров в реальном времени нужна отдельная модель распознавания речи.",
    },
    "meet.interpretation": {
      name: "Устный перевод на встрече",
      description: "Озвучивает перевод субтитров отдельно для каждого участника, включившего устный перевод.",
    },
  },
  "pl-PL": {
    "meet.liveInterpretation": {
      name: "Bezpośrednie tłumaczenie mowy",
      description: "Gdy agent prowadzący słucha, wysyła dźwięk osoby mówiącej do wybranego modelu na potrzeby prywatnego tłumaczenia. Pozostaw włączone tłumaczenie napisów i tłumaczenie ustne na wypadek awarii.",
    },
    "meet.agentLive": {
      name: "Głosowe pytania i odpowiedzi na spotkaniu",
      description: "Po przedstawieniu się agenta prowadzącego wysyła do wybranego modelu nagranie jednej skierowanej do niego publicznej wypowiedzi, aby uzyskać odpowiedź głosową. Zachowaj zwykły głos agenta jako zapasowy.",
    },
    "meet.agentSpeech": {
      name: "Głos agenta prowadzącego spotkanie",
      description: "Odczytuje odpowiedzi agenta prowadzącego podczas rozmowy przy użyciu wybranego modelu mowy.",
    },
    "meet.captionTranslation": {
      name: "Tłumaczenie napisów spotkania",
      description: "Wysyła tekst napisów do wybranego tłumacza, gdy uczestnik poprosi o tłumaczenie napisów lub tłumaczenie ustne. Napisy na żywo wymagają osobnego modelu rozpoznawania mowy.",
    },
    "meet.interpretation": {
      name: "Tłumaczenie ustne spotkania",
      description: "Odczytuje przetłumaczone napisy prywatnie uczestnikom, którzy włączyli tłumaczenie ustne.",
    },
  },
  "sk-SK": {
    "meet.liveInterpretation": {
      name: "Priamy preklad reči",
      description: "Keď agent moderátora počúva, posiela zvuk rečníka vybranému modelu na súkromné tlmočenie. Preklad titulkov a hlasové tlmočenie nechajte zapnuté ako zálohu.",
    },
    "meet.agentLive": {
      name: "Hlasové otázky a odpovede na stretnutí",
      description: "Po predstavení agenta moderátora odošle vybranému modelu zvuk jedného verejného príspevku adresovaného agentovi na hlasovú odpoveď. Bežný hlas agenta ponechajte nastavený ako záložný.",
    },
    "meet.agentSpeech": {
      name: "Hlas agenta moderátora",
      description: "Pomocou vybraného rečového modelu prehrá odpovede agenta moderátora v hovore.",
    },
    "meet.captionTranslation": {
      name: "Preklad titulkov stretnutia",
      description: "Keď účastník požiada o preklad titulkov alebo hlasové tlmočenie, odošle text titulkov vybranému prekladaču. Živé titulky vyžadujú samostatný model rozpoznávania reči.",
    },
    "meet.interpretation": {
      name: "Hlasové tlmočenie stretnutia",
      description: "Prevedie preložené titulky na súkromný zvuk pre účastníkov, ktorí zapli hlasové tlmočenie.",
    },
  },
  "id-ID": {
    "meet.liveInterpretation": {
      name: "Terjemahan suara langsung",
      description: "Saat agen pemandu mendengarkan, kirim audio pembicara ke model terpilih untuk penjurubahasaan pribadi. Biarkan terjemahan teks dan interpretasi suara aktif sebagai cadangan.",
    },
    "meet.agentLive": {
      name: "Tanya jawab suara dalam rapat",
      description: "Setelah agen pemandu memperkenalkan diri, kirim audio mikrofon dari satu pertanyaan terbuka yang ditujukan kepadanya ke model terpilih untuk dijawab dengan suara. Tetap atur suara biasa agen sebagai cadangan.",
    },
    "meet.agentSpeech": {
      name: "Suara agen pemandu rapat",
      description: "Menyintesis jawaban lisan agen pemandu dalam panggilan menggunakan model suara yang dipilih.",
    },
    "meet.captionTranslation": {
      name: "Terjemahan teks rapat",
      description: "Mengirim teks subtitel ke penerjemah pilihan saat peserta meminta terjemahan subtitel atau interpretasi suara. Teks langsung memerlukan model pengenalan ucapan terpisah.",
    },
    "meet.interpretation": {
      name: "Interpretasi suara rapat",
      description: "Mengubah subtitel rapat yang diterjemahkan menjadi audio pribadi bagi peserta yang mengaktifkan interpretasi suara.",
    },
  },
  "vi-VN": {
    "meet.liveInterpretation": {
      name: "Dịch trực tiếp giọng nói",
      description: "Khi tác nhân chủ trì lắng nghe, gửi âm thanh người nói đến mô hình đã chọn để phiên dịch riêng. Giữ bật phụ đề dịch và phiên dịch bằng giọng nói để dự phòng.",
    },
    "meet.agentLive": {
      name: "Hỏi đáp bằng giọng nói trong cuộc họp",
      description: "Sau khi tác nhân chủ trì tự giới thiệu, gửi âm thanh micrô của một lượt phát biểu công khai dành cho tác nhân đến mô hình đã chọn để nhận câu trả lời bằng giọng nói. Giữ cấu hình giọng nói thông thường của tác nhân để dự phòng.",
    },
    "meet.agentSpeech": {
      name: "Giọng của tác nhân chủ trì cuộc họp",
      description: "Dùng mô hình giọng nói đã chọn để phát câu trả lời của tác nhân chủ trì trong cuộc gọi.",
    },
    "meet.captionTranslation": {
      name: "Dịch phụ đề cuộc họp",
      description: "Gửi nội dung phụ đề đến trình dịch đã chọn khi người tham gia yêu cầu dịch phụ đề hoặc phiên dịch bằng giọng nói. Phụ đề trực tiếp cần mô hình nhận dạng giọng nói riêng.",
    },
    "meet.interpretation": {
      name: "Phiên dịch bằng giọng nói trong cuộc họp",
      description: "Chuyển phụ đề đã dịch thành âm thanh riêng cho những người bật phiên dịch bằng giọng nói.",
    },
  },
  "ar-SA": {
    "meet.liveInterpretation": {
      name: "ترجمة الكلام مباشرةً",
      description: "أثناء استماع الوكيل المضيف، يرسل صوت المتحدث إلى النموذج المحدد لتوفير ترجمة فورية خاصة. أبقِ ترجمة التسميات التوضيحية والترجمة الصوتية مفعّلتين احتياطيًا.",
    },
    "meet.agentLive": {
      name: "أسئلة وأجوبة صوتية في الاجتماع",
      description: "بعد أن يعرّف الوكيل المضيف بنفسه، يُرسل صوت مداخلة علنية واحدة موجّهة إليه إلى النموذج المحدد للحصول على إجابة صوتية. أبقِ صوت الوكيل المعتاد معدًّا احتياطيًا.",
    },
    "meet.agentSpeech": {
      name: "صوت وكيل استضافة الاجتماع",
      description: "يستخدم النموذج الصوتي المحدد لنطق ردود الوكيل المضيف في المكالمة.",
    },
    "meet.captionTranslation": {
      name: "ترجمة التسميات التوضيحية للاجتماع",
      description: "يرسل نص التسميات التوضيحية إلى المترجم المحدد عندما يطلب مشارك ترجمتها أو الحصول على ترجمة صوتية. تتطلب التسميات المباشرة نموذجًا مستقلًا للتعرّف على الكلام.",
    },
    "meet.interpretation": {
      name: "الترجمة الصوتية للاجتماعات",
      description: "يحوّل التسميات المترجمة إلى صوت خاص بكل مشارك يفعّل الترجمة الصوتية.",
    },
  },
  "fa-IR": {
    "meet.liveInterpretation": {
      name: "ترجمهٔ مستقیم گفتار",
      description: "وقتی عامل میزبان گوش می‌دهد، صدای گوینده را برای ترجمهٔ شفاهی خصوصی به مدل انتخابی می‌فرستد. ترجمهٔ زیرنویس و ترجمهٔ صوتی را برای حالت جایگزین روشن نگه دارید.",
    },
    "meet.agentLive": {
      name: "پرسش و پاسخ صوتی در جلسه",
      description: "پس از معرفی عامل میزبان، صدای میکروفون یک نوبت گفتار عمومی خطاب به آن را برای پاسخ صوتی به مدل انتخابی می‌فرستد. صدای عادی عامل را به‌عنوان جایگزین تنظیم نگه دارید.",
    },
    "meet.agentSpeech": {
      name: "صدای عامل میزبان جلسه",
      description: "با مدل گفتار انتخابی پاسخ‌های عامل میزبان را در تماس به صدا تبدیل و پخش می‌کند.",
    },
    "meet.captionTranslation": {
      name: "ترجمهٔ زیرنویس جلسه",
      description: "وقتی شرکت‌کننده ترجمهٔ زیرنویس یا ترجمهٔ شفاهی درخواست می‌کند، متن زیرنویس را به مترجم انتخابی می‌فرستد. زیرنویس زنده به مدل تشخیص گفتار جداگانه نیاز دارد.",
    },
    "meet.interpretation": {
      name: "ترجمهٔ شفاهی جلسه",
      description: "زیرنویس ترجمه‌شدهٔ جلسه را به‌صورت صدای خصوصی برای شرکت‌کنندگانی پخش می‌کند که ترجمهٔ شفاهی را فعال کرده‌اند.",
    },
  },
} satisfies Record<string, typeof zhCN>;
