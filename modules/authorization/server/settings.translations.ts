import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "authorization.audienceCandidates": {
      label: "每則共用回答檢查的來源數",
      description: "代理程式在通話或聊天室回答時，逐一檢查所有在場者讀取權限的來源數上限。超出的來源不會使用。",
    },
    "authorization.audiencePeople": {
      label: "逐一檢查權限的人數上限",
      description: "通話或聊天室超過此人數時，因無法確認所有人都有讀取權限，代理程式不會使用任何來源。",
    },
    "authorization.audienceSeconds": {
      label: "共用回答檢查結果的重用秒數",
      description: "每次回答都會重新確認通話或聊天室的成員。沒有人加入或離開時，最多可重用檢查結果 5 秒。撤銷權限最遲會在此期間結束時反映。",
    },
    "authorization.minimum.collaborators_invite": {
      label: "新增使用者的最低角色",
      description: "檔案管理者允許新增使用者時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.collaborators_view": {
      label: "查看存取權名單的最低角色",
      description: "檔案管理者允許查看存取權名單時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.comment": {
      label: "新增留言的最低角色",
      description: "檔案管理者允許新增留言時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.copy": {
      label: "複製內容的最低角色",
      description: "檔案管理者允許複製內容時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.take_out": {
      label: "下載、列印、匯出和建立副本的最低角色",
      description: "檔案管理者允許下載、列印、匯出和建立副本時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.shareWithMembers": {
      label: "與整個組織共用",
      description: "是否可以一次與組織所有成員共用檔案。一律不包含訪客。",
    },
  },
  "zh-HK": {
    "authorization.audienceCandidates": {
      label: "每個共用答覆檢查的來源數目",
      description: "代理程式在通話或聊天室回覆時，逐一檢查所有在場者讀取權限的來源數目上限。超出的來源不會使用。",
    },
    "authorization.audiencePeople": {
      label: "逐一檢查權限的人數上限",
      description: "通話或聊天室超過此人數時，因無法確認所有人都有讀取權限，代理程式不會使用任何來源。",
    },
    "authorization.audienceSeconds": {
      label: "共用答覆檢查結果的重用秒數",
      description: "每次回覆均會重新確認通話或聊天室的成員。沒有人加入或離開時，最多可重用檢查結果 5 秒。撤銷權限最遲會在此期限屆滿時反映。",
    },
    "authorization.minimum.collaborators_invite": {
      label: "新增用戶的最低角色",
      description: "檔案管理者允許新增用戶時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.collaborators_view": {
      label: "查看存取權名單的最低角色",
      description: "檔案管理者允許查看存取權名單時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.comment": {
      label: "新增評論的最低角色",
      description: "檔案管理者允許新增評論時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.copy": {
      label: "複製內容的最低角色",
      description: "檔案管理者允許複製內容時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.minimum.take_out": {
      label: "下載、列印、匯出和建立副本的最低角色",
      description: "檔案管理者允許下載、列印、匯出和建立副本時可指定的最低角色。檔案設定低於此門檻時，仍採用此角色。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者", "manager": "管理員" },
    },
    "authorization.shareWithMembers": {
      label: "與整個機構共用",
      description: "是否可一次過與機構所有成員共用檔案。一律不包括訪客。",
    },
  },
  "ja-JP": {
    "authorization.audienceCandidates": {
      label: "共有する回答ごとに確認する情報源の数",
      description: "通話やスペースでエージェントが回答する際、参加者全員の閲覧権限を確認する情報源の上限です。上限を超える情報源は使いません。",
    },
    "authorization.audiencePeople": {
      label: "一人ずつ権限を確認する人数の上限",
      description: "通話やスペースの参加者がこの人数を超えると、全員の閲覧権限を確認できないため、エージェントは情報源を一切使いません。",
    },
    "authorization.audienceSeconds": {
      label: "共有回答の確認結果を再利用する秒数",
      description: "回答のたびに通話やスペースの参加者を確認します。出入りがなければ確認結果を最長 5 秒間再利用します。権限の取り消しは遅くともこの時間内に反映されます。",
    },
    "authorization.minimum.collaborators_invite": {
      label: "ユーザーの追加に必要な最低ロール",
      description: "ファイル管理者がユーザーの追加に指定できる最低ロールです。これより低い設定のファイルにもこの下限が適用されます。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者", "manager": "管理者" },
    },
    "authorization.minimum.collaborators_view": {
      label: "アクセス権を持つユーザーの確認に必要な最低ロール",
      description: "ファイル管理者がアクセス権を持つユーザーの確認に指定できる最低ロールです。これより低い設定のファイルにもこの下限が適用されます。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者", "manager": "管理者" },
    },
    "authorization.minimum.comment": {
      label: "コメントの追加に必要な最低ロール",
      description: "ファイル管理者がコメントの追加に指定できる最低ロールです。これより低い設定のファイルにもこの下限が適用されます。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者", "manager": "管理者" },
    },
    "authorization.minimum.copy": {
      label: "コンテンツのコピーに必要な最低ロール",
      description: "ファイル管理者がコンテンツのコピーに指定できる最低ロールです。これより低い設定のファイルにもこの下限が適用されます。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者", "manager": "管理者" },
    },
    "authorization.minimum.take_out": {
      label: "ダウンロード、印刷、エクスポート、コピーの作成に必要な最低ロール",
      description: "ファイル管理者がダウンロード、印刷、エクスポート、コピーの作成に指定できる最低ロールです。これより低い設定のファイルにもこの下限が適用されます。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者", "manager": "管理者" },
    },
    "authorization.shareWithMembers": {
      label: "組織全体との共有",
      description: "ファイルを組織の全メンバーと一括共有できるかどうかを指定します。ゲストは常に対象外です。",
    },
  },
  "ko-KR": {
    "authorization.audienceCandidates": {
      label: "공유 답변당 확인할 출처 수",
      description: "통화나 스페이스에서 에이전트가 답변할 때 모든 참여자의 읽기 권한을 확인할 최대 출처 수입니다. 한도를 넘는 출처는 사용하지 않습니다.",
    },
    "authorization.audiencePeople": {
      label: "개별 권한 확인 최대 인원",
      description: "통화나 스페이스의 인원이 이 수를 넘으면 모두의 읽기 권한을 확인할 수 없으므로 에이전트가 어떤 출처도 사용하지 않습니다.",
    },
    "authorization.audienceSeconds": {
      label: "공유 답변 확인 결과 재사용 시간(초)",
      description: "답변마다 통화나 스페이스 참여자를 다시 확인합니다. 참여나 퇴장이 없으면 확인 결과를 최대 5초간 재사용합니다. 취소된 권한은 늦어도 이 시간 안에 반영됩니다.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "사용자 추가에 필요한 최소 역할",
      description: "파일 관리자가 사용자 추가에 허용할 수 있는 최소 역할입니다. 더 낮게 설정된 파일에도 이 기준이 적용됩니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자", "manager": "관리자" },
    },
    "authorization.minimum.collaborators_view": {
      label: "액세스 권한 보유자 확인에 필요한 최소 역할",
      description: "파일 관리자가 액세스 권한 보유자 확인에 허용할 수 있는 최소 역할입니다. 더 낮게 설정된 파일에도 이 기준이 적용됩니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자", "manager": "관리자" },
    },
    "authorization.minimum.comment": {
      label: "댓글 작성에 필요한 최소 역할",
      description: "파일 관리자가 댓글 작성에 허용할 수 있는 최소 역할입니다. 더 낮게 설정된 파일에도 이 기준이 적용됩니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자", "manager": "관리자" },
    },
    "authorization.minimum.copy": {
      label: "콘텐츠 복사에 필요한 최소 역할",
      description: "파일 관리자가 콘텐츠 복사에 허용할 수 있는 최소 역할입니다. 더 낮게 설정된 파일에도 이 기준이 적용됩니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자", "manager": "관리자" },
    },
    "authorization.minimum.take_out": {
      label: "다운로드, 인쇄, 내보내기 및 사본 만들기에 필요한 최소 역할",
      description: "파일 관리자가 다운로드, 인쇄, 내보내기 및 사본 만들기에 허용할 수 있는 최소 역할입니다. 더 낮게 설정된 파일에도 이 기준이 적용됩니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자", "manager": "관리자" },
    },
    "authorization.shareWithMembers": {
      label: "조직 전체와 공유",
      description: "모든 조직 구성원에게 한 번에 파일을 공유할 수 있는지 지정합니다. 게스트는 항상 제외됩니다.",
    },
  },
  "fr-FR": {
    "authorization.audienceCandidates": {
      label: "Sources vérifiées par réponse partagée",
      description: "Nombre maximal de sources dont l’agent vérifie l’accès pour chaque participant avant de répondre dans un appel ou un espace. Les autres sont écartées.",
    },
    "authorization.audiencePeople": {
      label: "Nombre maximal de personnes vérifiées individuellement",
      description: "Au-delà de cet effectif dans un appel ou un espace, l’agent ne peut garantir que tous ont accès aux sources et n’en utilise aucune.",
    },
    "authorization.audienceSeconds": {
      label: "Réutilisation du contrôle des réponses partagées (secondes)",
      description: "La présence est vérifiée à chaque réponse. Sans arrivée ni départ dans l’appel ou l’espace, le résultat est réutilisé au plus 5 secondes. Un retrait d’accès est détecté au plus tard à l’issue de ce délai.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Rôle minimal pour ajouter des personnes",
      description: "Rôle minimal que les gestionnaires du fichier peuvent autoriser pour ajouter des personnes. Ce seuil s’applique aussi aux fichiers dont le réglage est inférieur.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur", "manager": "Gestionnaire" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Rôle minimal pour voir qui a accès au fichier",
      description: "Rôle minimal que les gestionnaires du fichier peuvent autoriser pour voir qui a accès au fichier. Ce seuil s’applique aussi aux fichiers dont le réglage est inférieur.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur", "manager": "Gestionnaire" },
    },
    "authorization.minimum.comment": {
      label: "Rôle minimal pour commenter",
      description: "Rôle minimal que les gestionnaires du fichier peuvent autoriser pour commenter. Ce seuil s’applique aussi aux fichiers dont le réglage est inférieur.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur", "manager": "Gestionnaire" },
    },
    "authorization.minimum.copy": {
      label: "Rôle minimal pour copier le contenu",
      description: "Rôle minimal que les gestionnaires du fichier peuvent autoriser pour copier le contenu. Ce seuil s’applique aussi aux fichiers dont le réglage est inférieur.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur", "manager": "Gestionnaire" },
    },
    "authorization.minimum.take_out": {
      label: "Rôle minimal pour télécharger, imprimer, exporter ou créer des copies",
      description: "Rôle minimal que les gestionnaires du fichier peuvent autoriser pour télécharger, imprimer, exporter ou créer des copies. Ce seuil s’applique aussi aux fichiers dont le réglage est inférieur.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur", "manager": "Gestionnaire" },
    },
    "authorization.shareWithMembers": {
      label: "Partage avec toute l’organisation",
      description: "Autoriser le partage d’un fichier avec tous les membres à la fois. Les invités sont toujours exclus.",
    },
  },
  "de-DE": {
    "authorization.audienceCandidates": {
      label: "Geprüfte Quellen pro geteilter Antwort",
      description: "Maximale Zahl der Quellen, für die der Agent vor einer Antwort in einem Anruf oder Bereich den Zugriff aller Anwesenden prüft. Weitere Quellen bleiben ungenutzt.",
    },
    "authorization.audiencePeople": {
      label: "Höchstzahl einzeln geprüfter Personen",
      description: "Bei mehr Personen im Anruf oder Bereich nutzt der Agent keine Quellen, da sich der Lesezugriff aller nicht bestätigen lässt.",
    },
    "authorization.audienceSeconds": {
      label: "Gültigkeit der Zugriffsprüfung in Sekunden",
      description: "Die Teilnehmer eines Anrufs oder Bereichs werden bei jeder Antwort neu ermittelt. Bleibt die Gruppe gleich, gilt die Prüfung bis zu 5 Sekunden. Spätestens dann wird ein Zugriffsentzug erkannt.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Mindestrolle – Personen hinzufügen",
      description: "Untere Grenze für die von der Dateiverwaltung festgelegte Rolle für folgende Aktion: Personen hinzufügen. Sie gilt auch bei niedrigeren Dateieinstellungen.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter", "manager": "Verwalter" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Mindestrolle – Zugriffsberechtigte anzeigen",
      description: "Untere Grenze für die von der Dateiverwaltung festgelegte Rolle für folgende Aktion: Zugriffsberechtigte anzeigen. Sie gilt auch bei niedrigeren Dateieinstellungen.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter", "manager": "Verwalter" },
    },
    "authorization.minimum.comment": {
      label: "Mindestrolle – Kommentieren",
      description: "Untere Grenze für die von der Dateiverwaltung festgelegte Rolle für folgende Aktion: Kommentieren. Sie gilt auch bei niedrigeren Dateieinstellungen.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter", "manager": "Verwalter" },
    },
    "authorization.minimum.copy": {
      label: "Mindestrolle – Inhalte kopieren",
      description: "Untere Grenze für die von der Dateiverwaltung festgelegte Rolle für folgende Aktion: Inhalte kopieren. Sie gilt auch bei niedrigeren Dateieinstellungen.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter", "manager": "Verwalter" },
    },
    "authorization.minimum.take_out": {
      label: "Mindestrolle – Herunterladen, Drucken, Exportieren und Erstellen von Kopien",
      description: "Untere Grenze für die von der Dateiverwaltung festgelegte Rolle für folgende Aktion: Herunterladen, Drucken, Exportieren und Erstellen von Kopien. Sie gilt auch bei niedrigeren Dateieinstellungen.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter", "manager": "Verwalter" },
    },
    "authorization.shareWithMembers": {
      label: "Freigabe für die gesamte Organisation",
      description: "Ob eine Datei für alle Mitglieder der Organisation auf einmal freigegeben werden darf. Gäste sind immer ausgenommen.",
    },
  },
  "es-ES": {
    "authorization.audienceCandidates": {
      label: "Fuentes verificadas por respuesta compartida",
      description: "Máximo de fuentes cuyo acceso comprueba el agente para todos los presentes al responder en una llamada o espacio. Las demás se descartan.",
    },
    "authorization.audiencePeople": {
      label: "Máximo de personas verificadas individualmente",
      description: "Si hay más personas en la llamada o el espacio, el agente no usa fuentes porque no puede confirmar que todos puedan leerlas.",
    },
    "authorization.audienceSeconds": {
      label: "Segundos de reutilización de la comprobación de acceso",
      description: "Los participantes se comprueban en cada respuesta. Si nadie entra ni sale de la llamada o del espacio, el resultado se reutiliza hasta 5 segundos. Un acceso revocado se detecta como máximo al vencer ese plazo.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Rol mínimo para añadir personas",
      description: "Rol mínimo que los administradores de un archivo pueden permitir para añadir personas. Se aplica incluso si el archivo exige un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Rol mínimo para ver quién tiene acceso",
      description: "Rol mínimo que los administradores de un archivo pueden permitir para ver quién tiene acceso. Se aplica incluso si el archivo exige un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.comment": {
      label: "Rol mínimo para comentar",
      description: "Rol mínimo que los administradores de un archivo pueden permitir para comentar. Se aplica incluso si el archivo exige un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.copy": {
      label: "Rol mínimo para copiar contenido",
      description: "Rol mínimo que los administradores de un archivo pueden permitir para copiar contenido. Se aplica incluso si el archivo exige un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.take_out": {
      label: "Rol mínimo para descargar, imprimir, exportar y crear copias",
      description: "Rol mínimo que los administradores de un archivo pueden permitir para descargar, imprimir, exportar y crear copias. Se aplica incluso si el archivo exige un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.shareWithMembers": {
      label: "Compartir con toda la organización",
      description: "Permite compartir un archivo con todos los miembros a la vez. Nunca incluye a los invitados.",
    },
  },
  "ca-ES": {
    "authorization.audienceCandidates": {
      label: "Fonts comprovades per resposta compartida",
      description: "Màxim de fonts de les quals l’agent comprova l’accés de tots els presents en respondre en una trucada o un espai. Les altres es descarten.",
    },
    "authorization.audiencePeople": {
      label: "Màxim de persones comprovades individualment",
      description: "Amb més persones a la trucada o a l’espai, l’agent no usa cap font perquè no pot confirmar que tothom hi tingui accés.",
    },
    "authorization.audienceSeconds": {
      label: "Segons de reutilització de la comprovació d’accés",
      description: "Es comproven els participants a cada resposta. Si ningú entra ni surt de la trucada o l’espai, el resultat es reutilitza fins a 5 segons. Els accessos revocats es detecten com a màxim en aquest termini.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Rol mínim per afegir persones",
      description: "Rol mínim que els gestors del fitxer poden permetre per afegir persones. S’aplica també quan el fitxer exigeix un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Gestor" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Rol mínim per veure qui hi té accés",
      description: "Rol mínim que els gestors del fitxer poden permetre per veure qui hi té accés. S’aplica també quan el fitxer exigeix un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Gestor" },
    },
    "authorization.minimum.comment": {
      label: "Rol mínim per comentar",
      description: "Rol mínim que els gestors del fitxer poden permetre per comentar. S’aplica també quan el fitxer exigeix un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Gestor" },
    },
    "authorization.minimum.copy": {
      label: "Rol mínim per copiar contingut",
      description: "Rol mínim que els gestors del fitxer poden permetre per copiar contingut. S’aplica també quan el fitxer exigeix un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Gestor" },
    },
    "authorization.minimum.take_out": {
      label: "Rol mínim per baixar, imprimir, exportar i fer còpies",
      description: "Rol mínim que els gestors del fitxer poden permetre per baixar, imprimir, exportar i fer còpies. S’aplica també quan el fitxer exigeix un rol inferior.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor", "manager": "Gestor" },
    },
    "authorization.shareWithMembers": {
      label: "Compartir amb tota l’organització",
      description: "Permet compartir un fitxer amb tots els membres alhora. Mai no inclou els convidats.",
    },
  },
  "it-IT": {
    "authorization.audienceCandidates": {
      label: "Fonti verificate per risposta condivisa",
      description: "Numero massimo di fonti di cui l’agente verifica l’accesso per tutti i presenti prima di rispondere in una chiamata o uno spazio. Le altre vengono escluse.",
    },
    "authorization.audiencePeople": {
      label: "Numero massimo di persone verificate singolarmente",
      description: "Con più persone nella chiamata o nello spazio, l’agente non usa fonti perché non può verificare che tutti possano leggerle.",
    },
    "authorization.audienceSeconds": {
      label: "Durata del controllo di accesso in secondi",
      description: "I presenti vengono verificati a ogni risposta. Se nessuno entra o esce dalla chiamata o dallo spazio, il risultato si riutilizza per un massimo di 5 secondi. Le revoche vengono rilevate entro tale termine.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Ruolo minimo per aggiungere persone",
      description: "Ruolo minimo che i gestori di un file possono consentire per aggiungere persone. Vale anche se il file prevede un ruolo inferiore.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor", "manager": "Gestore" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Ruolo minimo per vedere chi ha accesso",
      description: "Ruolo minimo che i gestori di un file possono consentire per vedere chi ha accesso. Vale anche se il file prevede un ruolo inferiore.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor", "manager": "Gestore" },
    },
    "authorization.minimum.comment": {
      label: "Ruolo minimo per commentare",
      description: "Ruolo minimo che i gestori di un file possono consentire per commentare. Vale anche se il file prevede un ruolo inferiore.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor", "manager": "Gestore" },
    },
    "authorization.minimum.copy": {
      label: "Ruolo minimo per copiare contenuti",
      description: "Ruolo minimo che i gestori di un file possono consentire per copiare contenuti. Vale anche se il file prevede un ruolo inferiore.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor", "manager": "Gestore" },
    },
    "authorization.minimum.take_out": {
      label: "Ruolo minimo per scaricare, stampare, esportare e creare copie",
      description: "Ruolo minimo che i gestori di un file possono consentire per scaricare, stampare, esportare e creare copie. Vale anche se il file prevede un ruolo inferiore.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor", "manager": "Gestore" },
    },
    "authorization.shareWithMembers": {
      label: "Condivisione con tutta l’organizzazione",
      description: "Consente di condividere un file con tutti i membri in una volta sola. Gli ospiti sono sempre esclusi.",
    },
  },
  "pt-BR": {
    "authorization.audienceCandidates": {
      label: "Fontes verificadas por resposta compartilhada",
      description: "Máximo de fontes cujo acesso o agente verifica para todos os presentes ao responder em uma chamada ou espaço. As demais não são usadas.",
    },
    "authorization.audiencePeople": {
      label: "Máximo de pessoas verificadas individualmente",
      description: "Com mais pessoas na chamada ou no espaço, o agente não usa fontes, pois não pode confirmar que todos podem lê-las.",
    },
    "authorization.audienceSeconds": {
      label: "Validade da verificação de acesso em segundos",
      description: "Os participantes são verificados a cada resposta. Se ninguém entrar ou sair da chamada ou do espaço, o resultado é reutilizado por até 5 segundos. A revogação do acesso é detectada dentro desse prazo.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Função mínima para adicionar pessoas",
      description: "Função mínima que os gerentes do arquivo podem permitir para adicionar pessoas. Vale mesmo se o arquivo exigir uma função inferior.",
      options: { "viewer": "Leitor", "commenter": "Comentarista", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Função mínima para ver quem tem acesso",
      description: "Função mínima que os gerentes do arquivo podem permitir para ver quem tem acesso. Vale mesmo se o arquivo exigir uma função inferior.",
      options: { "viewer": "Leitor", "commenter": "Comentarista", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.comment": {
      label: "Função mínima para comentar",
      description: "Função mínima que os gerentes do arquivo podem permitir para comentar. Vale mesmo se o arquivo exigir uma função inferior.",
      options: { "viewer": "Leitor", "commenter": "Comentarista", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.copy": {
      label: "Função mínima para copiar conteúdo",
      description: "Função mínima que os gerentes do arquivo podem permitir para copiar conteúdo. Vale mesmo se o arquivo exigir uma função inferior.",
      options: { "viewer": "Leitor", "commenter": "Comentarista", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.minimum.take_out": {
      label: "Função mínima para baixar, imprimir, exportar e criar cópias",
      description: "Função mínima que os gerentes do arquivo podem permitir para baixar, imprimir, exportar e criar cópias. Vale mesmo se o arquivo exigir uma função inferior.",
      options: { "viewer": "Leitor", "commenter": "Comentarista", "editor": "Editor", "manager": "Administrador" },
    },
    "authorization.shareWithMembers": {
      label: "Compartilhamento com toda a organização",
      description: "Permite compartilhar um arquivo com todos os membros de uma vez. Convidados nunca são incluídos.",
    },
  },
  "ru-RU": {
    "authorization.audienceCandidates": {
      label: "Число проверяемых источников на общий ответ",
      description: "Для скольких источников агент проверяет доступ всех присутствующих при ответе в звонке или пространстве. Остальные источники не используются.",
    },
    "authorization.audiencePeople": {
      label: "Лимит индивидуальной проверки участников",
      description: "Если в звонке или пространстве больше участников, агент не использует источники, так как не может подтвердить доступ каждого к ним.",
    },
    "authorization.audienceSeconds": {
      label: "Срок действия проверки общего ответа в секундах",
      description: "Состав участников звонка или пространства сверяется при каждом ответе. Если никто не вошёл и не вышел, результат действует до 5 секунд. Отзыв доступа учитывается не позднее конца этого срока.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Минимальная роль — добавление пользователей",
      description: "Нижняя граница роли, которую может указать управляющий файлом для действия «добавление пользователей». Действует и для файлов с более низким порогом.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор", "manager": "Управляющий" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Минимальная роль — просмотр списка пользователей с доступом",
      description: "Нижняя граница роли, которую может указать управляющий файлом для действия «просмотр списка пользователей с доступом». Действует и для файлов с более низким порогом.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор", "manager": "Управляющий" },
    },
    "authorization.minimum.comment": {
      label: "Минимальная роль — комментирование",
      description: "Нижняя граница роли, которую может указать управляющий файлом для действия «комментирование». Действует и для файлов с более низким порогом.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор", "manager": "Управляющий" },
    },
    "authorization.minimum.copy": {
      label: "Минимальная роль — копирование содержимого",
      description: "Нижняя граница роли, которую может указать управляющий файлом для действия «копирование содержимого». Действует и для файлов с более низким порогом.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор", "manager": "Управляющий" },
    },
    "authorization.minimum.take_out": {
      label: "Минимальная роль — скачивание, печать, экспорт и создание копий",
      description: "Нижняя граница роли, которую может указать управляющий файлом для действия «скачивание, печать, экспорт и создание копий». Действует и для файлов с более низким порогом.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор", "manager": "Управляющий" },
    },
    "authorization.shareWithMembers": {
      label: "Общий доступ для всей организации",
      description: "Можно ли открыть доступ к файлу сразу всем участникам организации. Гости всегда исключены.",
    },
  },
  "pl-PL": {
    "authorization.audienceCandidates": {
      label: "Liczba źródeł sprawdzanych dla wspólnej odpowiedzi",
      description: "Dla ilu źródeł agent sprawdza dostęp wszystkich obecnych przed odpowiedzią w rozmowie lub przestrzeni. Pozostałe źródła pomija.",
    },
    "authorization.audiencePeople": {
      label: "Limit osób sprawdzanych indywidualnie",
      description: "Gdy w rozmowie lub przestrzeni jest więcej osób, agent nie używa źródeł, bo nie może potwierdzić, że wszyscy mają do nich dostęp.",
    },
    "authorization.audienceSeconds": {
      label: "Ważność wyniku kontroli dostępu w sekundach",
      description: "Przy każdej odpowiedzi sprawdzany jest skład rozmowy lub przestrzeni. Jeśli nikt nie dołączy ani nie odejdzie, wynik jest ważny do 5 sekund. Cofnięcie dostępu zostanie wykryte najpóźniej po tym czasie.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Minimalna rola – dodawanie osób",
      description: "Najniższa rola, jaką zarządzający plikiem mogą dopuścić do tej czynności: dodawanie osób. Obowiązuje też w plikach z niższym progiem.",
      options: { "viewer": "Czytelnik", "commenter": "Komentator", "editor": "Edytor", "manager": "Menedżer" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Minimalna rola – wyświetlanie osób z dostępem",
      description: "Najniższa rola, jaką zarządzający plikiem mogą dopuścić do tej czynności: wyświetlanie osób z dostępem. Obowiązuje też w plikach z niższym progiem.",
      options: { "viewer": "Czytelnik", "commenter": "Komentator", "editor": "Edytor", "manager": "Menedżer" },
    },
    "authorization.minimum.comment": {
      label: "Minimalna rola – komentowanie",
      description: "Najniższa rola, jaką zarządzający plikiem mogą dopuścić do tej czynności: komentowanie. Obowiązuje też w plikach z niższym progiem.",
      options: { "viewer": "Czytelnik", "commenter": "Komentator", "editor": "Edytor", "manager": "Menedżer" },
    },
    "authorization.minimum.copy": {
      label: "Minimalna rola – kopiowanie treści",
      description: "Najniższa rola, jaką zarządzający plikiem mogą dopuścić do tej czynności: kopiowanie treści. Obowiązuje też w plikach z niższym progiem.",
      options: { "viewer": "Czytelnik", "commenter": "Komentator", "editor": "Edytor", "manager": "Menedżer" },
    },
    "authorization.minimum.take_out": {
      label: "Minimalna rola – pobieranie, drukowanie, eksport i tworzenie kopii",
      description: "Najniższa rola, jaką zarządzający plikiem mogą dopuścić do tej czynności: pobieranie, drukowanie, eksport i tworzenie kopii. Obowiązuje też w plikach z niższym progiem.",
      options: { "viewer": "Czytelnik", "commenter": "Komentator", "editor": "Edytor", "manager": "Menedżer" },
    },
    "authorization.shareWithMembers": {
      label: "Udostępnianie całej organizacji",
      description: "Czy można udostępnić plik wszystkim członkom organizacji naraz. Goście są zawsze wykluczeni.",
    },
  },
  "sk-SK": {
    "authorization.audienceCandidates": {
      label: "Počet zdrojov overených pre zdieľanú odpoveď",
      description: "Najvyšší počet zdrojov, ku ktorým agent pred odpoveďou v hovore alebo priestore overí prístup všetkých prítomných. Ďalšie zdroje nepoužije.",
    },
    "authorization.audiencePeople": {
      label: "Najviac jednotlivo overovaných osôb",
      description: "Pri vyššom počte ľudí v hovore či priestore agent nepoužije žiadne zdroje, keďže nevie overiť prístup všetkých.",
    },
    "authorization.audienceSeconds": {
      label: "Platnosť kontroly prístupu v sekundách",
      description: "Účastníci hovoru alebo priestoru sa zisťujú pri každej odpovedi. Ak sa nikto nepridá ani neodíde, výsledok platí najviac 5 sekúnd. Zrušenie prístupu sa zistí najneskôr po tomto čase.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Minimálna rola – pridávanie ľudí",
      description: "Najnižšia rola, ktorú môžu správcovia súboru povoliť pre činnosť „pridávanie ľudí“. Platí aj pre súbory s nižším nastavením.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor", "manager": "Správca" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Minimálna rola – zobrazenie osôb s prístupom",
      description: "Najnižšia rola, ktorú môžu správcovia súboru povoliť pre činnosť „zobrazenie osôb s prístupom“. Platí aj pre súbory s nižším nastavením.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor", "manager": "Správca" },
    },
    "authorization.minimum.comment": {
      label: "Minimálna rola – komentovanie",
      description: "Najnižšia rola, ktorú môžu správcovia súboru povoliť pre činnosť „komentovanie“. Platí aj pre súbory s nižším nastavením.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor", "manager": "Správca" },
    },
    "authorization.minimum.copy": {
      label: "Minimálna rola – kopírovanie obsahu",
      description: "Najnižšia rola, ktorú môžu správcovia súboru povoliť pre činnosť „kopírovanie obsahu“. Platí aj pre súbory s nižším nastavením.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor", "manager": "Správca" },
    },
    "authorization.minimum.take_out": {
      label: "Minimálna rola – sťahovanie, tlač, export a vytváranie kópií",
      description: "Najnižšia rola, ktorú môžu správcovia súboru povoliť pre činnosť „sťahovanie, tlač, export a vytváranie kópií“. Platí aj pre súbory s nižším nastavením.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor", "manager": "Správca" },
    },
    "authorization.shareWithMembers": {
      label: "Zdieľanie s celou organizáciou",
      description: "Či možno zdieľať súbor so všetkými členmi organizácie naraz. Hostia sú vždy vylúčení.",
    },
  },
  "id-ID": {
    "authorization.audienceCandidates": {
      label: "Jumlah sumber yang diperiksa per jawaban bersama",
      description: "Jumlah maksimum sumber yang aksesnya diperiksa agen untuk semua peserta saat menjawab di panggilan atau ruang. Sumber lainnya tidak digunakan.",
    },
    "authorization.audiencePeople": {
      label: "Jumlah maksimum orang yang diperiksa satu per satu",
      description: "Jika peserta panggilan atau ruang melebihi batas ini, agen tidak menggunakan sumber apa pun karena tidak dapat memastikan semua peserta boleh membacanya.",
    },
    "authorization.audienceSeconds": {
      label: "Masa berlaku pemeriksaan akses (detik)",
      description: "Peserta panggilan atau ruang diperiksa setiap kali menjawab. Jika tidak ada yang masuk atau keluar, hasil dipakai hingga 5 detik. Pencabutan akses terdeteksi paling lambat saat waktu ini habis.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Peran minimum untuk menambahkan orang",
      description: "Peran terendah yang dapat diizinkan pengelola file untuk menambahkan orang. Batas ini juga berlaku pada file dengan setelan lebih rendah.",
      options: { "viewer": "Pelihat", "commenter": "Pemberi komentar", "editor": "Editor", "manager": "Pengelola" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Peran minimum untuk melihat siapa yang memiliki akses",
      description: "Peran terendah yang dapat diizinkan pengelola file untuk melihat siapa yang memiliki akses. Batas ini juga berlaku pada file dengan setelan lebih rendah.",
      options: { "viewer": "Pelihat", "commenter": "Pemberi komentar", "editor": "Editor", "manager": "Pengelola" },
    },
    "authorization.minimum.comment": {
      label: "Peran minimum untuk memberi komentar",
      description: "Peran terendah yang dapat diizinkan pengelola file untuk memberi komentar. Batas ini juga berlaku pada file dengan setelan lebih rendah.",
      options: { "viewer": "Pelihat", "commenter": "Pemberi komentar", "editor": "Editor", "manager": "Pengelola" },
    },
    "authorization.minimum.copy": {
      label: "Peran minimum untuk menyalin konten",
      description: "Peran terendah yang dapat diizinkan pengelola file untuk menyalin konten. Batas ini juga berlaku pada file dengan setelan lebih rendah.",
      options: { "viewer": "Pelihat", "commenter": "Pemberi komentar", "editor": "Editor", "manager": "Pengelola" },
    },
    "authorization.minimum.take_out": {
      label: "Peran minimum untuk mendownload, mencetak, mengekspor, dan membuat salinan",
      description: "Peran terendah yang dapat diizinkan pengelola file untuk mendownload, mencetak, mengekspor, dan membuat salinan. Batas ini juga berlaku pada file dengan setelan lebih rendah.",
      options: { "viewer": "Pelihat", "commenter": "Pemberi komentar", "editor": "Editor", "manager": "Pengelola" },
    },
    "authorization.shareWithMembers": {
      label: "Berbagi dengan seluruh organisasi",
      description: "Izinkan berbagi file dengan semua anggota organisasi sekaligus. Tamu selalu dikecualikan.",
    },
  },
  "vi-VN": {
    "authorization.audienceCandidates": {
      label: "Số nguồn kiểm tra cho mỗi câu trả lời chung",
      description: "Số nguồn tối đa mà tác nhân kiểm tra quyền đọc của mọi người khi trả lời trong cuộc gọi hoặc không gian. Các nguồn khác không được dùng.",
    },
    "authorization.audiencePeople": {
      label: "Số người tối đa được kiểm tra riêng",
      description: "Nếu số người trong cuộc gọi hoặc không gian vượt mức này, tác nhân không dùng nguồn nào vì không thể xác minh mọi người đều có quyền đọc.",
    },
    "authorization.audienceSeconds": {
      label: "Số giây dùng lại kết quả kiểm tra câu trả lời chung",
      description: "Kiểm tra người có mặt trong cuộc gọi hoặc không gian mỗi khi trả lời. Nếu không ai vào hoặc rời đi, dùng lại kết quả tối đa 5 giây. Hệ thống sẽ nhận ra quyền bị thu hồi chậm nhất khi hết thời gian này.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "Vai trò tối thiểu để thêm người",
      description: "Vai trò thấp nhất mà người quản lý tệp có thể cho phép để thêm người. Mức này vẫn áp dụng khi tệp đặt yêu cầu thấp hơn.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa", "manager": "Người quản lý" },
    },
    "authorization.minimum.collaborators_view": {
      label: "Vai trò tối thiểu để xem ai có quyền truy cập",
      description: "Vai trò thấp nhất mà người quản lý tệp có thể cho phép để xem ai có quyền truy cập. Mức này vẫn áp dụng khi tệp đặt yêu cầu thấp hơn.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa", "manager": "Người quản lý" },
    },
    "authorization.minimum.comment": {
      label: "Vai trò tối thiểu để nhận xét",
      description: "Vai trò thấp nhất mà người quản lý tệp có thể cho phép để nhận xét. Mức này vẫn áp dụng khi tệp đặt yêu cầu thấp hơn.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa", "manager": "Người quản lý" },
    },
    "authorization.minimum.copy": {
      label: "Vai trò tối thiểu để sao chép nội dung",
      description: "Vai trò thấp nhất mà người quản lý tệp có thể cho phép để sao chép nội dung. Mức này vẫn áp dụng khi tệp đặt yêu cầu thấp hơn.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa", "manager": "Người quản lý" },
    },
    "authorization.minimum.take_out": {
      label: "Vai trò tối thiểu để tải xuống, in, xuất và tạo bản sao",
      description: "Vai trò thấp nhất mà người quản lý tệp có thể cho phép để tải xuống, in, xuất và tạo bản sao. Mức này vẫn áp dụng khi tệp đặt yêu cầu thấp hơn.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa", "manager": "Người quản lý" },
    },
    "authorization.shareWithMembers": {
      label: "Chia sẻ với toàn tổ chức",
      description: "Cho phép chia sẻ tệp với mọi thành viên tổ chức cùng lúc. Luôn loại trừ khách.",
    },
  },
  "ar-SA": {
    "authorization.audienceCandidates": {
      label: "عدد المصادر المفحوصة لكل رد مشترك",
      description: "أقصى عدد من المصادر التي يتحقّق الوكيل من إمكانية وصول جميع الحاضرين إليها عند الرد في مكالمة أو مساحة. لا تُستخدم المصادر الزائدة.",
    },
    "authorization.audiencePeople": {
      label: "الحد الأقصى لعدد الأشخاص الذين يتم فحصهم فرديًا",
      description: "إذا تجاوز عدد الحاضرين في المكالمة أو المساحة هذا الحد، فلن يستخدم الوكيل أي مصدر لتعذّر التأكد من قدرة الجميع على قراءته.",
    },
    "authorization.audienceSeconds": {
      label: "مدة إعادة استخدام نتيجة فحص الرد المشترك بالثواني",
      description: "تُراجع قائمة الحاضرين مع كل رد. إذا لم ينضم أحد إلى المكالمة أو المساحة أو يغادرها، تُستخدم النتيجة لمدة أقصاها 5 ثوانٍ. يُكتشف سحب الإذن في موعد لا يتجاوز نهاية هذه المدة.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "الحد الأدنى للدور المطلوب من أجل إضافة أشخاص",
      description: "أدنى دور يمكن لمديري الملف السماح له بتنفيذ هذا الإجراء: إضافة أشخاص. يسري أيضًا على الملفات التي حُدّد لها دور أدنى.",
      options: { "viewer": "مُشاهد", "commenter": "معلّق", "editor": "محرّر", "manager": "مدير" },
    },
    "authorization.minimum.collaborators_view": {
      label: "الحد الأدنى للدور المطلوب من أجل معرفة من لديه إذن الوصول",
      description: "أدنى دور يمكن لمديري الملف السماح له بتنفيذ هذا الإجراء: معرفة من لديه إذن الوصول. يسري أيضًا على الملفات التي حُدّد لها دور أدنى.",
      options: { "viewer": "مُشاهد", "commenter": "معلّق", "editor": "محرّر", "manager": "مدير" },
    },
    "authorization.minimum.comment": {
      label: "الحد الأدنى للدور المطلوب من أجل التعليق",
      description: "أدنى دور يمكن لمديري الملف السماح له بتنفيذ هذا الإجراء: التعليق. يسري أيضًا على الملفات التي حُدّد لها دور أدنى.",
      options: { "viewer": "مُشاهد", "commenter": "معلّق", "editor": "محرّر", "manager": "مدير" },
    },
    "authorization.minimum.copy": {
      label: "الحد الأدنى للدور المطلوب من أجل نسخ المحتوى",
      description: "أدنى دور يمكن لمديري الملف السماح له بتنفيذ هذا الإجراء: نسخ المحتوى. يسري أيضًا على الملفات التي حُدّد لها دور أدنى.",
      options: { "viewer": "مُشاهد", "commenter": "معلّق", "editor": "محرّر", "manager": "مدير" },
    },
    "authorization.minimum.take_out": {
      label: "الحد الأدنى للدور المطلوب من أجل التنزيل والطباعة والتصدير وإنشاء النسخ",
      description: "أدنى دور يمكن لمديري الملف السماح له بتنفيذ هذا الإجراء: التنزيل والطباعة والتصدير وإنشاء النسخ. يسري أيضًا على الملفات التي حُدّد لها دور أدنى.",
      options: { "viewer": "مُشاهد", "commenter": "معلّق", "editor": "محرّر", "manager": "مدير" },
    },
    "authorization.shareWithMembers": {
      label: "المشاركة مع المؤسسة بأكملها",
      description: "السماح بمشاركة الملف مع جميع أعضاء المؤسسة دفعة واحدة. يُستثنى الضيوف دائمًا.",
    },
  },
  "fa-IR": {
    "authorization.audienceCandidates": {
      label: "تعداد منابع بررسی‌شده برای هر پاسخ مشترک",
      description: "حداکثر تعداد منابعی که عامل هنگام پاسخ در تماس یا فضا، دسترسی همهٔ حاضران به آن‌ها را بررسی می‌کند. منابع اضافی استفاده نمی‌شوند.",
    },
    "authorization.audiencePeople": {
      label: "حداکثر شمار افراد برای بررسی جداگانه",
      description: "اگر شمار افراد در تماس یا فضا بیشتر باشد، عامل از هیچ منبعی استفاده نمی‌کند چون نمی‌تواند دسترسی همه برای خواندن آن را تأیید کند.",
    },
    "authorization.audienceSeconds": {
      label: "مدت استفادهٔ دوباره از نتیجهٔ بررسی پاسخ مشترک به ثانیه",
      description: "در هر پاسخ فهرست حاضران تماس یا فضا دوباره بررسی می‌شود. اگر کسی وارد یا خارج نشود، نتیجه تا ۵ ثانیه قابل استفاده است. لغو دسترسی حداکثر تا پایان این مدت شناسایی می‌شود.",
    },
    "authorization.minimum.collaborators_invite": {
      label: "حداقل نقش برای افزودن افراد",
      description: "پایین‌ترین نقشی که مدیران فایل می‌توانند برای افزودن افراد مجاز کنند. این حد برای فایل‌هایی با نقش پایین‌تر هم اعمال می‌شود.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر", "manager": "مدیر" },
    },
    "authorization.minimum.collaborators_view": {
      label: "حداقل نقش برای مشاهدهٔ افراد دارای دسترسی",
      description: "پایین‌ترین نقشی که مدیران فایل می‌توانند برای مشاهدهٔ افراد دارای دسترسی مجاز کنند. این حد برای فایل‌هایی با نقش پایین‌تر هم اعمال می‌شود.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر", "manager": "مدیر" },
    },
    "authorization.minimum.comment": {
      label: "حداقل نقش برای ثبت نظر",
      description: "پایین‌ترین نقشی که مدیران فایل می‌توانند برای ثبت نظر مجاز کنند. این حد برای فایل‌هایی با نقش پایین‌تر هم اعمال می‌شود.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر", "manager": "مدیر" },
    },
    "authorization.minimum.copy": {
      label: "حداقل نقش برای کپی کردن محتوا",
      description: "پایین‌ترین نقشی که مدیران فایل می‌توانند برای کپی کردن محتوا مجاز کنند. این حد برای فایل‌هایی با نقش پایین‌تر هم اعمال می‌شود.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر", "manager": "مدیر" },
    },
    "authorization.minimum.take_out": {
      label: "حداقل نقش برای بارگیری، چاپ، خروجی گرفتن و ایجاد رونوشت",
      description: "پایین‌ترین نقشی که مدیران فایل می‌توانند برای بارگیری، چاپ، خروجی گرفتن و ایجاد رونوشت مجاز کنند. این حد برای فایل‌هایی با نقش پایین‌تر هم اعمال می‌شود.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر", "manager": "مدیر" },
    },
    "authorization.shareWithMembers": {
      label: "اشتراک‌گذاری با کل سازمان",
      description: "آیا می‌توان فایل را یک‌باره با همهٔ اعضای سازمان به اشتراک گذاشت. مهمانان هرگز شامل نمی‌شوند.",
    },
  },
} satisfies Record<string, typeof zhCN>;
