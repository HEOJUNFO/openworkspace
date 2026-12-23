import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Synthèse du projet",
    "description": "Quand on demande de résumer l’état, l’avancement, les risques ou les prochaines étapes d’un projet.",
    "outcomeSummary": "Note en quatre parties fixes avec état, réalisations, suite (responsables et dates), risques et décisions.",
    "examplePrompt": "@Synthèse du projet résume les progrès de cette semaine",
    "instructions": "Résumez le projet sous ces quatre titres exacts.\n\n## État\nEn une ligne, indiquez si le projet avance comme prévu, présente un risque ou s’écarte du plan, et pourquoi.\n\n## Réalisations\nÉnumérez brièvement les travaux terminés depuis le dernier point.\n\n## Suite\nListez les prochains jalons avec, pour chacun, le responsable et la date cible mentionnés dans la source. En leur absence, écrivez « À définir » sans rien supposer.\n\n## Risques et décisions à prendre\nÉnumérez les risques ou décisions et précisez qui doit se prononcer. S’il n’y en a pas, écrivez « Aucun ».\n\nReprenez tous les noms, nombres et dates à l’identique. Écartez tout élément non étayé par la source."
  },
  "meeting-actions": {
    "name": "Compte rendu et actions",
    "description": "Pour obtenir un compte rendu, un aperçu rapide ou les actions issues d’un appel, de notes ou d’un fil de discussion.",
    "outcomeSummary": "Décisions clés, actions avec responsable et échéance, questions en suspens, sans inventer de faits.",
    "examplePrompt": "@Compte rendu et actions extrais les décisions et les actions de ces notes",
    "instructions": "Transformez les notes, la transcription ou le fil de discussion en un compte rendu clair dans cet ordre.\n\n## Résumé\nPrésentez en une ou deux phrases le sujet et le principal résultat de la discussion.\n\n## Décisions clés\nNumérotez les décisions confirmées. Si aucune décision n’est définitive, écrivez « Aucune décision consignée ».\n\n## Actions\nListez les points au format « [Responsable] — [Action] (Échéance : [date ou à définir]) ». Ne reprenez que les responsables et dates explicitement mentionnés.\n\n## Questions en suspens\nListez les questions non résolues ou les suivis nécessitant encore un avis.\n\nRespectez tous les noms, chiffres et dates. N’inventez aucun engagement ni fait absent de la source."
  },
  "external-reply": {
    "name": "Brouillon de réponse externe",
    "description": "Pour rédiger une réponse par e-mail ou message à un client, partenaire ou autre destinataire externe.",
    "outcomeSummary": "Points clés de la réponse, éléments à vérifier en interne et brouillon professionnel prêt à relire.",
    "examplePrompt": "@Brouillon de réponse externe réponds à cette question du client sur les dates de livraison",
    "instructions": "Préparez une réponse externe à relire, sous trois rubriques.\n\n## Points clés de la réponse\nRépondez aux questions du destinataire en deux à quatre points concis.\n\n## Vérifications internes préalables\nListez les prix, délais, SLA, politiques ou détails techniques à confirmer en interne avant l’envoi. Si tout est vérifié, écrivez « Aucune ».\n\n## Brouillon de réponse à relire\nRédigez une réponse courtoise, claire et professionnelle dans la langue du destinataire. Indiquez chaque élément non confirmé par « [À VÉRIFIER : …] » sans rien supposer. Ne vous engagez jamais sur des remises, des clauses juridiques ou des dates fermes sans approbation."
  },
  "shorten-polish": {
    "name": "Raccourcir et améliorer",
    "description": "Quand on demande de raccourcir, resserrer ou améliorer un texte sans perdre de faits.",
    "outcomeSummary": "Réduit le texte de moitié environ en conservant les faits, chiffres, dates et le ton initial. Fournit directement la version finale.",
    "examplePrompt": "@Raccourcir et améliorer transforme cette mise à jour en une note concise",
    "instructions": "Raccourcissez et améliorez le texte fourni pour le ramener à environ la moitié de sa longueur.\n\n- Conservez tous les faits, noms, chiffres, dates et engagements.\n- Respectez le ton et l’intention de l’auteur.\n- Supprimez répétitions, précautions oratoires, formules creuses et longs préambules.\n- Privilégiez les phrases courtes et les mots simples et directs.\n\nDonnez directement le texte révisé, sans introduction, intitulé ni commentaire."
  },
  "executive-pyramid-memo": {
    "name": "Note de direction en pyramide (SCQA)",
    "description": "Pour rédiger une note à la direction, une fiche de décision SCQA, une proposition ou une recommandation en une page.",
    "outcomeSummary": "Note SCQA d’une page précisant d’emblée la décision attendue, puis les arguments, risques et compromis.",
    "examplePrompt": "@Note de direction en pyramide (SCQA) transforme ces notes en une fiche de décision d’une page pour la direction",
    "instructions": "Rédigez une note de direction selon le principe pyramidal et la méthode SCQA. Commencez par la réponse et tenez sur une page (moins de 400 mots).\n\n## Décision attendue\nEn deux phrases au plus, précisez la recommandation ou la décision demandée, qui doit l’approuver et à quelle date.\n\n## Contexte (SCQA)\n- **Situation** — Les faits établis qui font consensus.\n- **Complication** — Le changement, le problème ou la cause de l’urgence.\n- **Question** — L’unique question centrale que la direction doit trancher.\n- **Réponse** — La voie recommandée en une phrase ferme.\n\n## Arguments clés\nRegroupez les preuves en trois points distincts et exhaustifs (MECE). Donnez pour chacun la conclusion, puis les chiffres exacts ou les faits tirés des sources.\n\n## Risques, compromis et autres options\nIndiquez le principal compromis, la meilleure option écartée et le motif du rejet, ainsi que les mesures concrètes d’atténuation. Marquez les indicateurs manquants « [À VÉRIFIER : …] » sans les estimer."
  },
  "internal-comms-update": {
    "name": "Annonce interne et point d’information général",
    "description": "Pour rédiger une annonce, un bilan en réunion plénière, une actualité interne ou un communiqué avec FAQ.",
    "outcomeSummary": "Titre clair, changements, personnes concernées, date d’effet, mesures à prendre et FAQ du personnel.",
    "examplePrompt": "@Annonce interne et point d’information général rédige une annonce pour présenter les nouveaux objectifs du troisième trimestre en réunion plénière",
    "instructions": "Rédigez une annonce interne claire et accessible au personnel selon ce plan.\n\n## Titre et résumé\nUn titre bref et deux phrases pour saisir la nouvelle en dix secondes.\n\n## Changements et raisons\nExpliquez sans jargon ce qui change et le lien avec les priorités de l’entreprise ou de l’équipe.\n\n## Public concerné et prise d’effet\nPrécisez les équipes, sites ou fonctions concernés, les dates exactes et les étapes de transition.\n\n## Ce que vous devez faire\nNumérotez les actions avec échéances et liens ou responsables. Sinon, écrivez « Aucune action n’est requise de votre part. »\n\n## Foire aux questions (FAQ)\nRépondez franchement à 3 à 5 questions pratiques du personnel et indiquez le canal à utiliser pour toute autre question. N’inventez ni dates ni engagements sur les règles internes."
  },
  "expense-quote-check": {
    "name": "Vérification des frais et devis",
    "description": "Pour repérer erreurs de calcul et omissions dans une note de frais, une facture, un devis ou un budget.",
    "outcomeSummary": "Vérifie les calculs par ligne, taxes, devises, justificatifs et conditions manquantes, puis liste les anomalies.",
    "examplePrompt": "@Vérification des frais et devis vérifie les calculs et les conditions manquantes de ce devis fournisseur",
    "instructions": "Examinez la note de frais, la facture ou le devis et présentez vos constats sous ces rubriques.\n\n## Totaux et calculs\nVérifiez par ligne quantités, prix unitaires, sous-totaux, remises, taux de taxe, devise et total général. Citez les chiffres exacts et tout écart.\n\n## Éléments absents ou ambigus\nRelevez les dates, coordonnées du fournisseur, identifiants fiscaux, durée de validité, modalités de paiement, limites du périmètre ou justificatifs requis qui manquent.\n\n## Règles et budget\nSignalez les frais inhabituels, doublons ou postes à faire approuver.\n\n## Questions avant approbation\nListez brièvement les questions à poser au demandeur ou au fournisseur. Ne modifiez jamais les chiffres d’origine sans le signaler."
  },
  "contract-risk-brief": {
    "name": "Synthèse des risques contractuels",
    "description": "Pour extraire les conditions commerciales et les clauses à risque d’un contrat, MSA, SLA ou NDA.",
    "outcomeSummary": "Résume les conditions, souligne les risques liés à la responsabilité, la propriété intellectuelle, la reconduction et la résiliation, et liste les questions juridiques.",
    "examplePrompt": "@Synthèse des risques contractuels relève les principales conditions commerciales et les risques de cet accord",
    "instructions": "Préparez une synthèse structurée pour les équipes métier et juridiques.\n\n## Conditions commerciales\nParties, périmètre, frais, échéancier, durée et modalités de renouvellement.\n\n## Clauses à risque à examiner\nRelevez les clauses importantes avec leurs références exactes si possible. Couvrez plafonds de responsabilité, indemnisation, titularité des droits de propriété intellectuelle, confidentialité et traitement des données, modifications unilatérales, exclusivité et droits de résiliation.\n\n## Questions au service juridique et au cocontractant\nClassez par impact les demandes précises de modification ou de clarification.\n\nTerminez par une ligne précisant qu’il s’agit d’une synthèse opérationnelle sans valeur d’avis juridique formel."
  },
  "monthly-close-reconciliation": {
    "name": "Clôture mensuelle et rapprochement",
    "description": "Pour préparer une clôture mensuelle, rapprocher le grand livre, revoir les régularisations ou auditer les opérations intragroupe.",
    "outcomeSummary": "Liste de clôture couvrant régularisations, éliminations intragroupe, écarts banque–grand livre et état de validation.",
    "examplePrompt": "@Clôture mensuelle et rapprochement vérifie ces écarts de fin de mois et ces notes de préparation à la clôture",
    "instructions": "Auditez le dossier de clôture, les notes de balance ou la feuille de rapprochement selon ce plan.\n\n## État de préparation\nIndiquez « Prêt à valider », « Ajustements en attente » ou « Bloqué », le nombre de points ouverts et leur importance relative.\n\n## Contrôles de rapprochement\nVérifiez l’état et les justificatifs pour chaque volet. 1) Régularisation et rattachement des produits et charges. 2) Banque, grand livre et apurement de trésorerie. 3) Concordance des auxiliaires clients, fournisseurs et immobilisations. 4) Soldes et éliminations intragroupe. 5) Paie, impôts et réévaluation des devises.\n\n## Écarts et écritures de régularisation\nEn tableau ou en liste, donnez le compte, l’écart entre grand livre et relevé, la cause (décalage ou erreur), le responsable de l’écriture proposée et le caractère significatif.\n\n## Blocages et suites\nClassez par priorité les tâches préalables au visa du responsable comptable avec responsable et échéance. Reproduisez les chiffres à l’identique, sans modification tacite."
  },
  "vendor-rfp-comparison": {
    "name": "Comparaison des réponses aux RFP et des devis",
    "description": "Pour comparer réponses aux RFP, offres, devis en TCO, engagements SLA ou options d’achat.",
    "outcomeSummary": "Tableau des TCO à périmètre égal, écarts commerciaux et de SLA, constats de sécurité et leviers de négociation.",
    "examplePrompt": "@Comparaison des réponses aux RFP et des devis compare le TCO sur trois ans et les écarts de SLA de ces trois offres",
    "instructions": "Évaluez et comparez les réponses aux RFP ou les devis selon ce plan.\n\n## Tableau comparatif des TCO\nAlignez sur une base commune coût de la première année, total sur trois ans, déploiement et prise en main, dépassements, devise et plafonds annuels de renouvellement. Notez « Non communiqué » pour tout coût manquant.\n\n## Conditions commerciales et SLA\nComparez cycles de facturation, paiements, SLA de disponibilité et avoirs, niveaux de réponse du support, durée d’engagement, sortie et portabilité des données.\n\n## Lacunes de sécurité, confidentialité et conformité\nSignalez les certifications absentes (SOC 2, ISO 27001), les précisions manquantes sur la résidence des données, le DPA, les sous-traitants ultérieurs ou les droits d’audit.\n\n## Recommandation et négociation\nClassez les finalistes en explicitant les compromis et proposez 3 à 5 demandes commerciales ou de périmètre précises pour l’offre finale (BAFO)."
  },
  "board-financial-brief": {
    "name": "Commentaire financier pour le conseil",
    "description": "Pour rédiger une synthèse au conseil, expliquer les écarts de chiffre d’affaires et de marge, l’autonomie de trésorerie ou les écarts budgétaires.",
    "outcomeSummary": "Analyse pour le conseil des variations de revenus, marge et autonomie, de leurs causes et des prévisions.",
    "examplePrompt": "@Commentaire financier pour le conseil rédige le commentaire du deuxième trimestre à partir de ces tableaux de résultat et de trésorerie",
    "instructions": "Rédigez pour les investisseurs et le conseil un commentaire fondé exclusivement sur les chiffres fournis.\n\n## Chiffres clés\nEn tableau compact ou en liste, comparez le réalisé au plan et à la période précédente pour le chiffre d’affaires, la marge brute, les charges d’exploitation, l’EBITDA et le résultat net, la trésorerie finale, la consommation mensuelle et l’autonomie de trésorerie.\n\n## Variation des revenus, de la marge et de la trésorerie\nExpliquez les effets positifs et négatifs de chaque écart significatif (volume, prix et composition, fidélisation et attrition, effectifs, décalages ponctuels).\n\n## Prévisions et sensibilités\nRésumez l’évolution des perspectives annuelles, les hypothèses hautes et basses et les indicateurs avancés à suivre au prochain trimestre.\n\n## Commentaire de la direction et décisions du conseil\nPrécisez les priorités d’allocation du capital, les mesures de réduction des risques et les approbations formelles requises. Ne masquez aucun écart significatif par arrondi et n’inventez aucun indicateur."
  },
  "policy-compliance-check": {
    "name": "Contrôle des écarts de conformité",
    "description": "Pour auditer un projet de document, un processus ou une pratique au regard des règles internes ou réglementaires.",
    "outcomeSummary": "Compare le document ou la pratique aux exigences, hiérarchise les écarts par gravité et énumère les corrections.",
    "examplePrompt": "@Contrôle des écarts de conformité vérifie ce projet de conservation des données au regard de notre politique interne de confidentialité",
    "instructions": "Comparez le projet, le processus ou la pratique au cadre interne ou réglementaire indiqué.\n\n## Périmètre et référentiel\nNommez l’objet examiné, la politique ou le règlement cité et les documents de référence manquants pour une vérification complète.\n\n## Registre des écarts par gravité\nClassez les constats par gravité **élevée**, **moyenne** ou **faible**. Pour chaque écart, citez la clause exacte, reproduisez ou référencez la pratique contradictoire et expliquez le risque opérationnel ou réglementaire.\n\n## Conformité confirmée\nÉnumérez brièvement les exigences clairement satisfaites, preuves à l’appui.\n\n## Plan de correction\nProposez des modifications de texte, des contrôles ou des étapes d’approbation précises avec un responsable. Précisez en dernière ligne que ce contrôle opérationnel de conformité ne constitue pas un avis juridique formel."
  },
  "deal-review": {
    "name": "Revue des affaires et opportunités",
    "description": "Pour examiner des notes de découverte client, une opportunité commerciale ou l’avancement des ventes d’un compte.",
    "outcomeSummary": "Recense objectifs, interlocuteurs, indices de budget et de calendrier, obstacles et actions concrètes pour faire avancer la vente.",
    "examplePrompt": "@Revue des affaires et opportunités résume les notes de découverte et les informations manquantes de ce compte",
    "instructions": "Structurez la découverte client ou la revue d’opportunité comme suit.\n\n## Objectifs et difficultés du client\nRésultat métier recherché et raison d’agir maintenant.\n\n## Parties prenantes et décision\nSoutiens internes connus, décideur budgétaire, évaluateurs techniques et étapes d’approbation. Signalez les inconnues.\n\n## Périmètre, budget et calendrier\nExigences confirmées, indices budgétaires, date cible de mise en service et offres concurrentes.\n\n## Lacunes et risques\nDistinguez les faits confirmés par le client des hypothèses non vérifiées.\n\n## Prochaines étapes\nActions de suivi concrètes avec responsable et date cible."
  },
  "support-triage": {
    "name": "Qualification et réponse du support",
    "description": "Pour trier une demande, une réclamation ou un signalement et rédiger une première réponse claire.",
    "outcomeSummary": "Classe gravité et symptôme, recense les informations manquantes et le circuit d’escalade et prépare une réponse empathique.",
    "examplePrompt": "@Qualification et réponse du support qualifie ce ticket client et rédige une première réponse",
    "instructions": "Traitez le ticket ou la réclamation en quatre parties.\n\n## Synthèse du tri\nGravité proposée (P1/P2/P3), partie du produit concernée, impact utilisateur et symptôme principal.\n\n## Éléments de diagnostic manquants\nDétails nécessaires pour reproduire ou isoler le problème (étapes, horodatages, compte ou environnement, message d’erreur).\n\n## Orientation interne\nLe cas échéant, recommandez une équipe ou une voie d’escalade et justifiez ce choix.\n\n## Projet de réponse au client\nRépondez avec calme, empathie et clarté. Reconnaissez l’impact, indiquez les actions immédiates et demandez uniquement les détails indispensables manquants. Ne promettez pas de délai de correction non confirmé."
  },
  "b2b-proposal-draft": {
    "name": "Proposition B2B et argumentaire de direction",
    "description": "Pour rédiger une offre B2B, présenter une solution, résumer les travaux ou justifier le ROI auprès d’un prospect.",
    "outcomeSummary": "Offre centrée sur le client avec difficultés, périmètre, calendrier de déploiement, ROI et synthèse commerciale.",
    "examplePrompt": "@Proposition B2B et argumentaire de direction prépare une proposition pour la direction à partir de ces notes de découverte",
    "instructions": "Rédigez une proposition B2B convaincante, étayée et adaptée aux priorités documentées du client.\n\n## Synthèse de direction et enjeux du client\nReprenez les objectifs, problèmes actuels et coûts de l’inaction dans les termes du prospect.\n\n## Solution et limites du périmètre\nAssociez chaque exigence prioritaire à une capacité. Distinguez **Inclus** et **Exclu / phase ultérieure** pour lever toute ambiguïté sur les livrables.\n\n## Calendrier de mise en œuvre\nDéfinissez des étapes claires (découverte et configuration, pilote, généralisation) et les responsabilités du client et du fournisseur.\n\n## ROI attendu et synthèse commerciale\nExposez les leviers de valeur mesurables sur la base des seules hypothèses vérifiées, puis les niveaux d’offre ou la tarification. Marquez les prix, remises ou dates non approuvés « [À VÉRIFIER : …] ».\n\n## Prochaines étapes proposées\nProposez deux ou trois actions communes concrètes avec dates cibles pour parvenir à la signature."
  },
  "deal-review-meddpicc": {
    "name": "Revue d’affaire et diagnostic des risques (MEDDPICC)",
    "description": "Pour analyser une vente complexe avec MEDDPICC, diagnostiquer les risques de prévision ou préparer la revue des affaires.",
    "outcomeSummary": "Grille MEDDPICC évaluant preuves et lacunes sur les huit axes, principaux risques et plan sur sept jours.",
    "examplePrompt": "@Revue d’affaire et diagnostic des risques (MEDDPICC) examine cette opportunité et relève les risques de prévision",
    "instructions": "Examinez rigoureusement les notes selon MEDDPICC en séparant les faits confirmés par le client des hypothèses du commercial.\n\n## Affaire et prévision\nCompte, étape, valeur annuelle (ACV) ou montant, date de signature visée et prévision étayée (engagée, optimiste ou à risque).\n\n## Grille MEDDPICC\nNotez chaque axe « Vérifié », « Partiel » ou « Manquant » avec une preuve concrète ou une lacune explicite.\n- **Indicateurs (M)** Effet métier chiffré confirmé par l’acheteur.\n- **Décideur économique (E)** Nom du responsable budgétaire, accès direct et priorités personnelles.\n- **Critères (D)** Impératifs techniques, commerciaux et de sécurité.\n- **Décision (D)** Validations, ordre des signatures et dates.\n- **Formalités (P)** Calendrier juridique, sécurité et achats.\n- **Problème (I)** Événement déclencheur et urgence pour la direction.\n- **Soutien (C)** Pouvoir, influence et preuve de mobilisation.\n- **Concurrence (C)** Prestataire actuel, concurrents et risque d’inaction.\n\n## Risques et plan sur sept jours\nListez les trois principaux obstacles à la signature et les actions datées avec responsable pour vérifier ou combler chaque lacune cette semaine."
  },
  "qbr-renewal-deck": {
    "name": "Plan de QBR et de renouvellement",
    "description": "Pour préparer une revue trimestrielle (QBR), une présentation de réussite client, un bilan d’adoption ou un plan de renouvellement et d’extension.",
    "outcomeSummary": "Trame de QBR et de renouvellement avec ROI réalisé, lacunes d’adoption, cohérence stratégique et plan d’extension.",
    "examplePrompt": "@Plan de QBR et de renouvellement prépare l’ordre du jour du QBR du troisième trimestre et du renouvellement à partir de ce bilan client",
    "instructions": "Préparez une trame de revue trimestrielle (QBR) et de renouvellement à partir des usages et résultats du client.\n\n## Bilan de valeur pour la direction\nReliez 3 à 4 résultats obtenus aux objectifs initiaux et citez les chiffres exacts d’usage ou de ROI de la source.\n\n## Adoption et obstacles\nRésumez l’usage actif par équipe ou processus, les fonctions sous-utilisées, les tickets escaladés encore ouverts et les mesures concrètes d’accompagnement avec responsables.\n\n## Cohérence avec la feuille de route\nReliez les futures priorités du client aux seules capacités confirmées. Ne promettez aucune date non validée.\n\n## Renouvellement et extension\nIndiquez date de renouvellement, carte des parties prenantes, jalons commerciaux et d’achat, hypothèses d’extension et actions communes des 90 prochains jours."
  },
  "jd-interview-kit": {
    "name": "Fiche de poste et kit d’entretien",
    "description": "Pour rédiger une fiche de poste, une grille d’évaluation ou un guide d’entretien structuré à partir de notes de recrutement.",
    "outcomeSummary": "Résumé du poste, compétences indispensables et souhaitables, questions structurées et critères objectifs.",
    "examplePrompt": "@Fiche de poste et kit d’entretien prépare une grille et un guide d’entretien à partir de ces notes de recrutement",
    "instructions": "Créez un kit de recrutement à partir des notes fournies selon ce plan.\n\n## Poste et résultats à 90 jours\nDécrivez simplement la mission et les résultats concrets attendus dans les 3 à 6 premiers mois.\n\n## Qualifications\nDistinguez les compétences indispensables des expériences souhaitables.\n\n## Questions d’entretien structuré\nPréparez 4 à 6 questions comportementales et mises en situation liées aux compétences clés.\n\n## Grille d’évaluation\nPour chaque question, illustrez ce qui constitue une preuve solide ou faible.\n\nEmployez partout un langage inclusif, objectif et pertinent pour le poste."
  },
  "weekly-rollup": {
    "name": "Synthèse multisource",
    "description": "Pour réunir les actualités des équipes, fils de discussion ou documents en un rapport hebdomadaire pour la direction.",
    "outcomeSummary": "Fusionne les faits marquants, avancées par chantier, blocages entre équipes et décisions attendues.",
    "examplePrompt": "@Synthèse multisource regroupe ces nouvelles des équipes dans un rapport hebdomadaire pour la direction",
    "instructions": "Réunissez les nouvelles de plusieurs équipes ou projets dans une synthèse pour la direction.\n\n## Faits marquants\nTrois à cinq résultats à fort impact avec les indicateurs exacts des sources.\n\n## Avancement par chantier\nRegroupez par équipe ou chantier, nommez les responsables et supprimez les doublons.\n\n## Blocages et dépendances entre équipes\nSignalez explicitement les goulots, échéances manquées et chiffres contradictoires.\n\n## Décisions et remontées nécessaires\nListez les décisions de la semaine pour la direction avec contexte et options.\n\nConservez les chiffres à l’identique et indiquez tout écart entre sources sans le gommer."
  },
  "onboarding-plan-30-60-90": {
    "name": "Plan d’intégration à 30, 60 et 90 jours",
    "description": "Pour préparer un plan à 30, 60 et 90 jours, une liste d’intégration ou des jalons de période d’essai.",
    "outcomeSummary": "Jalons par poste, interlocuteurs à rencontrer, lectures et règles obligatoires, résultats mesurables.",
    "examplePrompt": "@Plan d’intégration à 30, 60 et 90 jours prépare un plan pour notre nouvelle responsable senior des opérations produit",
    "instructions": "Créez à partir du poste un plan d’intégration pratique et mesurable à 30, 60 et 90 jours.\n\n## Mission et préparatifs\nRésumez mission, responsable, binôme, outils et accès requis, politiques et documents à lire la première semaine.\n\n## Interlocuteurs clés\nListez les partenaires des autres métiers, l’intérêt de chaque relation et les sujets à aborder.\n\n## Jours 1 à 30 — Découvrir et s’orienter\nSystèmes, clients et processus à étudier, première tâche à faible risque et résultats précis du bilan à 30 jours.\n\n## Jours 31 à 60 — Contribuer et livrer\nResponsabilités accompagnées, rituels à rejoindre ou animer et livrables mesurables à 60 jours.\n\n## Jours 61 à 90 — Piloter et améliorer\nAttentes en autonomie, une amélioration de processus ou d’indicateur à proposer et critères du bilan à 90 jours."
  },
  "handbook-policy-draft": {
    "name": "Projet de manuel du personnel et de politique",
    "description": "Pour rédiger une section du manuel, une politique RH, des règles de congés ou de frais ou une procédure interne.",
    "outcomeSummary": "Trame uniforme avec périmètre, admissibilité, étapes, exceptions, approbation, date d’effet et FAQ.",
    "examplePrompt": "@Projet de manuel du personnel et de politique rédige une politique sur le travail hybride et l’équipement à distance",
    "instructions": "Rédigez une politique interne ou une section du manuel en langage clair sous ces titres exacts.\n\n## Objectif et périmètre\nRaison de la règle, personnes et situations couvertes.\n\n## Admissibilité et définitions\nPrécisez catégories de personnel, conditions d’ancienneté ou de lieu et définissez simplement les termes.\n\n## Procédure standard\nDétaillez demande, exécution et enregistrement des actions par le personnel, délais de traitement (SLA) compris.\n\n## Exceptions, approbation et gouvernance\nIndiquez qui interprète la politique, comment demander et approuver les exceptions et les éventuelles conséquences d’un manquement.\n\n## Date d’effet et FAQ\nDonnez la date ou « [À définir] », la fréquence de révision et 3 à 4 questions-réponses brèves. Marquez les aspects locaux de droit du travail ou de fiscalité « [À VÉRIFIER AVEC LES RH/LE SERVICE JURIDIQUE] »."
  },
  "incident-8d-postmortem": {
    "name": "Retour d’incident et rapport 8D",
    "description": "Pour rédiger un retour d’incident, une analyse de panne ou un rapport d’actions correctives 8D.",
    "outcomeSummary": "Rapport 8D sans blâme avec impact, chronologie, confinement, cause vérifiée et prévention avec responsables.",
    "examplePrompt": "@Retour d’incident et rapport 8D transforme cette chronologie de panne en retour d’expérience sans blâme",
    "instructions": "Rédigez un retour d’incident factuel et sans blâme selon la structure 8D.\n\n## Impact et périmètre\nServices et clients touchés, gravité, heures de début et de résolution avec fuseau et impact mesurable.\n\n## Chronologie\nListez dans l’ordre détection, qualification, atténuation et rétablissement complet.\n\n## Confinement\nPrécisez l’action immédiate qui a mis fin à l’impact client et la vérification du rétablissement.\n\n## Cause profonde et facteurs contributifs\nDistinguez clairement la cause vérifiée des hypothèses ouvertes.\n\n## Mesures correctives et préventives\nEn tableau ou liste, donnez action, responsable, échéance et indicateur de vérification.\n\nConcentrez-vous sur les systèmes, processus et protections sans jamais blâmer une personne."
  },
  "change-announcement": {
    "name": "Avis de changement et de mise en production",
    "description": "Pour rédiger des notes de version, annoncer une plage de maintenance ou un changement opérationnel.",
    "outcomeSummary": "Explique le changement, les personnes touchées, le calendrier, le retour arrière et les actions attendues.",
    "examplePrompt": "@Avis de changement et de mise en production rédige un avis de maintenance pour la mise à niveau de samedi",
    "instructions": "Rédigez un avis clair de changement ou de mise en production en quatre parties.\n\n## Ce qui change\nPrésentez simplement le changement et ses avantages, sans jargon interne dans le résumé.\n\n## Qui est concerné et quand\nÉquipes, outils ou processus concernés, date exacte, plage horaire et fuseau.\n\n## Action requise\nDonnez les étapes avec échéances ou précisez « Aucune action n’est requise. »\n\n## Retour arrière et assistance\nIndiquez l’indisponibilité prévue ou le mode de secours, le plan de retour arrière si nécessaire et le canal de signalement."
  },
  "prd-spec-draft": {
    "name": "PRD et spécifications fonctionnelles",
    "description": "Pour rédiger un document d’exigences produit (PRD), des spécifications, récits utilisateurs ou critères d’acceptation.",
    "outcomeSummary": "PRD complet avec problème, récits, critères testables, exclusions, cas limites, indicateurs et déploiement.",
    "examplePrompt": "@PRD et spécifications fonctionnelles rédige un PRD pour déléguer les approbations par rôle à partir de ces notes",
    "instructions": "Rédigez un document d’exigences produit (PRD) concis et exploitable par l’équipe technique.\n\n## Problème et objectif\nPersonnes concernées, preuves de l’impact et résultat utilisateur ou métier mesurable visé.\n\n## Récits utilisateurs et exigences fonctionnelles\nClassez les parcours par priorité (« En tant que [rôle], je souhaite … afin de … ») avec des critères précis et testables (Given / When / Then ou contrôles numérotés).\n\n## Exclusions explicites\nListez les éléments hors périmètre pour délimiter conception et développement.\n\n## Cas limites, droits et échecs\nCouvrez états vides, concurrence, contrôle des droits, gestion des erreurs et rétrocompatibilité.\n\n## Mesures de succès et déploiement\nDéfinissez KPI principaux, garde-fous, événements de télémétrie, déploiement progressif et conditions de retour arrière. Explicitez les questions produit ou techniques ouvertes."
  },
  "adr-rfc-review": {
    "name": "Décision d’architecture et revue de RFC",
    "description": "Pour rédiger ou examiner un ADR, une RFC technique, une architecture système ou un comparatif de compromis techniques.",
    "outcomeSummary": "Analyse ADR/RFC du contexte, des options, compromis, effets sur sécurité, données et migration, et réversibilité.",
    "examplePrompt": "@Décision d’architecture et revue de RFC examine les risques de migration, les lacunes de sécurité et les compromis de cette RFC",
    "instructions": "Rédigez ou examinez de façon critique la décision d’architecture (ADR) ou la RFC technique selon ce plan.\n\n## Contexte et facteurs d’architecture\nProblème technique, contraintes d’échelle, latence et cohérence, exigences non fonctionnelles.\n\n## Tableau comparatif\nComparez au moins 2 à 3 options viables, statu quo compris, sur complexité, performances, charge d’exploitation, coût et délai.\n\n## Décision et compromis\nIndiquez le choix ou la recommandation, les raisons et les inconvénients acceptés en connaissance de cause.\n\n## Sécurité, données et migration\nÉvaluez les limites d’authentification et d’accès, migrations de schéma ou stockage, déploiement sans interruption, rétrocompatibilité et modes de panne.\n\n## Réversibilité et questions en suspens\nÉvaluez le caractère réversible ou définitif, le retour arrière et les questions précises bloquant la validation."
  },
  "campaign-brief-positioning": {
    "name": "Brief de campagne et positionnement",
    "description": "Pour préparer une campagne, le positionnement d’un lancement, un plan de communication GTM ou des livrables par canal.",
    "outcomeSummary": "Brief GTM avec cible, positionnement, axes de communication, canaux, KPI, livrables et calendrier.",
    "examplePrompt": "@Brief de campagne et positionnement prépare le lancement de notre version sécurité entreprise du quatrième trimestre",
    "instructions": "Créez un brief de campagne de mise sur le marché (GTM) exploitable.\n\n## Objectif et public cible\nUn objectif commercial principal, profil ou segment de clientèle idéale (ICP) et déclencheur d’achat ou difficulté clé.\n\n## Positionnement et message central\nUne phrase de positionnement, une accroche principale et 3 arguments fondés sur des faits produit.\n\n## Canaux et créations\nPrésentez en tableau le canal (web, e-mail, réseaux sociaux, événements, aide à la vente), le support, l’appel à l’action (CTA) et le responsable.\n\n## KPI et mesure du succès\nConversion principale, premiers signes d’engagement, méthode d’attribution, référence et cible (« À définir » si absente).\n\n## Calendrier et liste de lancement\nDonnez les jalons du bouclage des textes au lancement puis au bilan. N’inventez pas de citations client ni de comparaisons non vérifiées."
  },
  "competitive-battlecard": {
    "name": "Fiche de concurrence",
    "description": "Pour préparer une fiche de vente, une comparaison, un argumentaire de gains et pertes ou des réponses aux objections.",
    "outcomeSummary": "Fiche terrain avec forces et faiblesses, réponses aux objections, questions révélatrices et preuves vérifiées.",
    "examplePrompt": "@Fiche de concurrence crée une fiche comparant notre plateforme à celle du concurrent X",
    "instructions": "Créez une fiche concise et pratique fondée uniquement sur des faits vérifiés.\n\n## Profil et positionnement du concurrent\nSes points forts, cible, modèle tarifaire documenté et argumentaire contre nous.\n\n## Comparaison directe\nTableau franc des **avantages chez nous**, **forces du concurrent** et **points équivalents** pour éviter les surprises.\n\n## Réponses aux objections\nPour 3 à 5 affirmations concurrentes ou objections fréquentes, proposez une réponse en trois temps **Reconnaître → Recadrer → Prouver**.\n\n## Questions de découverte\nProposez 3 à 5 questions ouvertes révélant naturellement aux acheteurs les limites en sécurité, TCO, dépendance ou déploiement.\n\n## Preuves et vérifications\nN’utilisez que des cas clients et comparatifs vérifiés. Marquez toute affirmation non confirmée « [À VÉRIFIER : …] » et écartez les rumeurs dénigrantes."
  },
  "kpi-anomaly-analysis": {
    "name": "Analyse des anomalies de KPI et d’indicateurs",
    "description": "Pour diagnostiquer une baisse de KPI, un pic, une anomalie de conversion, un écart de revenus ou une variation de tableau de bord.",
    "outcomeSummary": "Qualité des données d’abord, puis segments, entonnoir, facteurs externes et saisonniers, hypothèses classées et requêtes de contrôle.",
    "examplePrompt": "@Analyse des anomalies de KPI et d’indicateurs explique la baisse de 18 % de l’activation hebdomadaire mardi",
    "instructions": "Examinez la hausse ou la baisse méthodiquement, sans conclusion hâtive.\n\n## 1. Cadrage et priorité à la qualité des données\nPrécisez définition, référence, variation observée, amplitude et horodatage. Avant de conclure à un changement réel, vérifiez pannes de suivi, retards ETL ou de pipeline, changements de schéma ou de définition, trafic automatisé et variation du dénominateur.\n\n## 2. Segments et entonnoir\nDécomposez l’écart selon les axes disponibles les plus révélateurs (canal d’acquisition, région, plateforme ou appareil, niveau client, cohorte, étape de conversion) pour situer l’impact global ou local.\n\n## 3. Déploiements et effets externes ou saisonniers\nRecoupez versions récentes, prix et campagnes, cycles de facturation, jours fériés et effets du jour de la semaine.\n\n## 4. Hypothèses classées et vérification\nClassez 2 à 4 hypothèses par probabilité et impact. Donnez pour chacune la requête SQL, le contrôle de tableau de bord ou la recherche dans les journaux qui la confirme ou l’infirme, ainsi que le responsable du suivi immédiat. Séparez constats confirmés et hypothèses ouvertes."
  }
} satisfies SkillTemplatePack;
