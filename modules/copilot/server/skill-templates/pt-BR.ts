import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Resumo do projeto",
    "description": "Quando pedirem um resumo do andamento, progresso, riscos ou próximos passos de um projeto.",
    "outcomeSummary": "Resumo em quatro partes fixas com situação, entregas, próximos passos com responsáveis e datas, riscos e decisões.",
    "examplePrompt": "@Resumo do projeto resuma os avanços desta semana",
    "instructions": "Resuma o projeto usando exatamente estes quatro títulos.\n\n## Situação\nEm uma linha, diga se o projeto segue o plano, está em risco ou saiu do rumo e explique por quê.\n\n## Entregas\nListe em tópicos curtos o trabalho concluído desde a última atualização.\n\n## Próximos passos\nListe os próximos marcos e inclua para cada um o responsável e a data prevista, quando constarem na fonte. Escreva “A definir” quando não houver informação, sem fazer suposições.\n\n## Riscos e decisões pendentes\nListe os riscos ou decisões e indique quem precisa opinar. Se não houver nenhum, escreva “Nenhum”.\n\nMantenha todos os nomes, números e datas como no original. Omita o que não tiver respaldo na fonte."
  },
  "meeting-actions": {
    "name": "Ata e ações",
    "description": "Quando pedirem a ata, um resumo rápido ou as ações de uma chamada, de anotações ou de uma conversa.",
    "outcomeSummary": "Decisões principais, ações com responsável e prazo e questões em aberto, sem inventar fatos.",
    "examplePrompt": "@Ata e ações extraia as decisões e ações destas anotações",
    "instructions": "Transforme as anotações, a transcrição ou a conversa em um registro claro nesta ordem.\n\n## Resumo\nDescreva em uma ou duas frases o tema discutido e o principal resultado.\n\n## Decisões principais\nNumere as decisões confirmadas. Se nenhuma for definitiva, escreva “Nenhuma decisão registrada”.\n\n## Ações\nListe em tópicos no formato “[Responsável] — [Ação] (Prazo: [data ou a definir])”. Só atribua responsáveis e datas mencionados explicitamente na fonte.\n\n## Questões em aberto\nListe as dúvidas não resolvidas ou as pendências que ainda exigem contribuições.\n\nMantenha nomes, números e datas exatos. Nunca invente compromissos ou fatos que não constem na fonte."
  },
  "external-reply": {
    "name": "Rascunho de resposta externa",
    "description": "Quando pedirem uma resposta por e-mail ou mensagem para um cliente, parceiro ou outro contato externo.",
    "outcomeSummary": "Pontos principais, pendências de verificação interna e rascunho profissional pronto para revisão.",
    "examplePrompt": "@Rascunho de resposta externa responda a esta dúvida do cliente sobre as datas de entrega",
    "instructions": "Prepare uma resposta externa para revisão em três seções.\n\n## Pontos principais da resposta\nResponda às perguntas do destinatário em dois a quatro tópicos breves.\n\n## Verificar internamente primeiro\nListe preços, prazos, SLA, políticas ou detalhes técnicos que precisam de confirmação interna antes do envio. Se tudo estiver verificado, escreva “Nenhuma pendência”.\n\n## Rascunho de resposta para revisão\nEscreva uma resposta cordial, clara e profissional no idioma do destinatário. Marque detalhes não confirmados com “[VERIFICAR: …]” sem fazer suposições. Nunca prometa descontos, condições jurídicas ou datas definitivas sem aprovação."
  },
  "shorten-polish": {
    "name": "Encurtar e aprimorar",
    "description": "Quando pedirem para encurtar, enxugar ou aprimorar um texto sem perder fatos.",
    "outcomeSummary": "Reduz o texto a cerca da metade, mantém fatos, números, datas e o tom original e entrega diretamente a versão final.",
    "examplePrompt": "@Encurtar e aprimorar transforme esta atualização em uma nota curta e objetiva",
    "instructions": "Encurte e aprimore o texto fornecido até atingir aproximadamente metade do tamanho original.\n\n- Preserve todos os fatos, nomes, números, datas e compromissos.\n- Mantenha o tom e a intenção originais do autor.\n- Elimine repetições, rodeios, frases vazias e introduções longas.\n- Prefira frases curtas e palavras simples e diretas.\n\nEntregue o texto final revisado diretamente, sem introdução, rótulos ou comentários."
  },
  "executive-pyramid-memo": {
    "name": "Memorando executivo em pirâmide (SCQA)",
    "description": "Para redigir memorandos executivos, informes de decisão SCQA, propostas à liderança ou recomendações de uma página.",
    "outcomeSummary": "Memorando SCQA de uma página que começa com a decisão solicitada e apresenta evidências, riscos e concessões.",
    "examplePrompt": "@Memorando executivo em pirâmide (SCQA) transforme estas notas em um informe de decisão de uma página para a liderança",
    "instructions": "Redija um memorando executivo com o princípio da pirâmide e a estrutura SCQA. Comece pela resposta e limite-se a uma página (menos de 400 palavras).\n\n## Decisão solicitada\nEm até duas frases, detalhe a recomendação ou decisão solicitada, quem deve aprovar e até que data.\n\n## Contexto (SCQA)\n- **Situação** — Fatos de partida aceitos por todos.\n- **Complicação** — O que mudou, deu errado ou gerou urgência.\n- **Pergunta** — A única questão central que a liderança deve resolver.\n- **Resposta** — O caminho recomendado em uma frase firme.\n\n## Argumentos principais\nAgrupe as evidências em três tópicos distintos e exaustivos (MECE). Abra cada um com a conclusão e acrescente números exatos ou fatos da fonte.\n\n## Riscos, concessões e alternativas\nIndique a principal concessão, a melhor alternativa descartada e o motivo, e medidas concretas de mitigação. Marque indicadores ausentes com “[VERIFICAR: …]” sem fazer estimativas."
  },
  "internal-comms-update": {
    "name": "Comunicado interno e informe para toda a equipe",
    "description": "Para redigir anúncios corporativos, informes para a reunião geral, notícias internas ou comunicados com perguntas frequentes.",
    "outcomeSummary": "Título claro, mudanças, pessoas afetadas, início da vigência, ações e dúvidas frequentes da equipe.",
    "examplePrompt": "@Comunicado interno e informe para toda a equipe redija um informe para a reunião geral anunciando as novas metas do terceiro trimestre",
    "instructions": "Escreva um comunicado interno claro e acessível à equipe seguindo esta estrutura.\n\n## Título e resumo\nUm título curto e duas frases para transmitir a notícia em dez segundos.\n\n## O que muda e por quê\nExplique a mudança sem jargão e relacione-a às prioridades da empresa ou da equipe.\n\n## Quem é afetado e a partir de quando\nIndique equipes, locais ou funções afetadas, datas exatas de vigência e marcos da transição.\n\n## O que você precisa fazer\nNumere os passos com prazos e links ou responsáveis. Se não houver tarefas, escreva “Você não precisa fazer nada”.\n\n## Perguntas frequentes (FAQ)\nResponda com franqueza a 3 a 5 dúvidas práticas da equipe e informe o canal para outras perguntas. Não invente datas ou compromissos sobre políticas."
  },
  "expense-quote-check": {
    "name": "Conferência de despesas e cotações",
    "description": "Para detectar erros de cálculo e omissões em pedidos de reembolso, faturas, cotações ou tabelas de orçamento.",
    "outcomeSummary": "Confere cálculos por item, impostos, moedas, comprovantes e condições ausentes e destaca anomalias em uma lista.",
    "examplePrompt": "@Conferência de despesas e cotações confira os cálculos e as condições ausentes nesta cotação do fornecedor",
    "instructions": "Revise o pedido de reembolso, a fatura ou a cotação e apresente os resultados assim.\n\n## Totais e cálculos\nConfira por item quantidades, preços unitários, subtotais, descontos, alíquotas, moeda e total geral. Cite números exatos e indique divergências.\n\n## Itens ausentes ou pouco claros\nSinalize a falta de datas, dados do fornecedor, identificadores fiscais, prazo de validade, condições de pagamento, limites do escopo ou comprovantes obrigatórios.\n\n## Políticas e orçamento\nDestaque cobranças incomuns, itens duplicados ou que exijam aprovação.\n\n## Perguntas antes de aprovar\nListe brevemente as perguntas ao solicitante ou fornecedor. Nunca altere números originais sem avisar."
  },
  "contract-risk-brief": {
    "name": "Resumo de riscos contratuais",
    "description": "Para extrair condições comerciais e cláusulas de risco de contratos, MSA, SLA ou NDA.",
    "outcomeSummary": "Resume condições, destaca riscos de responsabilidade, propriedade intelectual, renovação e rescisão e lista perguntas para o jurídico.",
    "examplePrompt": "@Resumo de riscos contratuais destaque as principais condições comerciais e os riscos deste acordo",
    "instructions": "Prepare um resumo estruturado para as áreas de negócios e jurídica.\n\n## Condições comerciais\nPartes, escopo, valores, cronograma de pagamentos, vigência e mecanismos de renovação.\n\n## Cláusulas de risco a revisar\nDestaque cláusulas relevantes com referências exatas às seções quando disponíveis. Inclua limites de responsabilidade, indenização, titularidade da propriedade intelectual, confidencialidade e tratamento de dados, alterações unilaterais, exclusividade e direitos de rescisão.\n\n## Perguntas ao jurídico e à contraparte\nClassifique por impacto os pedidos específicos de alteração ou esclarecimento.\n\nTermine com uma linha informando que o resumo da análise operacional não constitui parecer jurídico formal."
  },
  "monthly-close-reconciliation": {
    "name": "Fechamento mensal e conciliação",
    "description": "Para preparar o fechamento mensal, conciliar o razão, revisar apropriações ou auditar operações entre empresas do grupo.",
    "outcomeSummary": "Lista de fechamento com apropriações, eliminações intragrupo, diferenças entre banco e razão e condições para aprovação.",
    "examplePrompt": "@Fechamento mensal e conciliação revise estas divergências de fim de mês e as notas de preparação do fechamento",
    "instructions": "Audite o pacote de fechamento, as notas do balancete ou a planilha de conciliação conforme estas seções.\n\n## Situação do fechamento\nIndique “Pronto para aprovação”, “Ajustes pendentes” ou “Bloqueado”, a quantidade de pendências e um resumo da materialidade.\n\n## Controles de conciliação\nConfira situação e evidências de 1) apropriação e corte de receitas e despesas, 2) conciliação entre banco e razão e compensação de caixa, 3) conferência dos auxiliares de contas a receber, a pagar e imobilizado, 4) saldos e eliminações intragrupo, 5) folha, tributos e remensuração cambial.\n\n## Divergências e lançamentos de ajuste\nEm tabela ou lista, indique conta, diferença entre razão e extrato, causa (defasagem ou erro), responsável pelo lançamento proposto e sinalização de materialidade.\n\n## Impedimentos e próximas ações\nPriorize as pendências antes da aprovação da controladoria, com responsáveis e prazos. Reproduza os valores exatos sem alterá-los silenciosamente."
  },
  "vendor-rfp-comparison": {
    "name": "Comparação de RFPs e cotações de fornecedores",
    "description": "Para comparar respostas a RFPs, propostas, cotações de TCO, compromissos de SLA ou opções de compra.",
    "outcomeSummary": "Matriz de TCO em bases iguais, lacunas comerciais e de SLA, achados de segurança e pontos de negociação.",
    "examplePrompt": "@Comparação de RFPs e cotações de fornecedores compare o TCO de três anos e as lacunas de SLA destas três propostas",
    "instructions": "Avalie e compare respostas a RFPs ou cotações conforme estas seções.\n\n## Matriz de TCO normalizada\nCompare em uma tabela, na mesma base, primeiro ano, custo total em três anos, implantação e integração, uso excedente, moeda e limites de reajuste na renovação anual. Marque custos ausentes como “Não divulgado”.\n\n## Condições comerciais e SLA\nCompare ciclos de cobrança, pagamento, SLA de disponibilidade e créditos de serviço, níveis de resposta do suporte, fidelização, saída e portabilidade dos dados.\n\n## Lacunas de segurança, privacidade e conformidade\nDestaque certificações ausentes (SOC 2, ISO 27001), omissões sobre residência dos dados, DPA e suboperadores ou falta de direitos de auditoria.\n\n## Recomendação e negociação\nClassifique os finalistas explicando as concessões e liste de 3 a 5 pedidos concretos sobre condições comerciais ou escopo para a rodada de melhor oferta final (BAFO)."
  },
  "board-financial-brief": {
    "name": "Comentário financeiro para o conselho",
    "description": "Para resumos financeiros do conselho, análises de receita e margem, autonomia de caixa ou desvios orçamentários.",
    "outcomeSummary": "Relato executivo da evolução da receita, margem e autonomia de caixa, causas das variações e previsões.",
    "examplePrompt": "@Comentário financeiro para o conselho redija o comentário do segundo trimestre com estas tabelas de resultados e caixa",
    "instructions": "Escreva um comentário para investidores e conselho estritamente com os números fornecidos.\n\n## Panorama financeiro\nCompare o realizado com o plano e o período anterior em tabela ou lista curta de receita, margem bruta, despesas operacionais, EBITDA/lucro líquido, caixa final, consumo mensal e autonomia de caixa.\n\n## Variação de receita, margem e caixa\nExplique os fatores positivos e negativos de cada desvio relevante (volume, preço e mix, retenção e perda de clientes, quadro de pessoal, diferenças pontuais de período).\n\n## Previsão atualizada e sensibilidades\nResuma mudanças na perspectiva anual, hipóteses de alta e baixa e indicadores antecedentes a monitorar no próximo trimestre.\n\n## Comentário da gestão e pedidos ao conselho\nIndique brevemente prioridades de alocação de capital, mitigação de riscos e aprovações formais necessárias. Não esconda variações relevantes por arredondamento nem invente indicadores ausentes."
  },
  "policy-compliance-check": {
    "name": "Verificação de políticas e lacunas de conformidade",
    "description": "Para auditar minutas, fluxos ou práticas de negócio segundo políticas internas ou normas regulatórias.",
    "outcomeSummary": "Compara documentos ou práticas aos requisitos, classifica lacunas por gravidade e lista correções.",
    "examplePrompt": "@Verificação de políticas e lacunas de conformidade confira esta minuta de retenção de dados com nossa política interna de privacidade",
    "instructions": "Compare a minuta, o fluxo ou a prática com a política interna ou referência regulatória indicada.\n\n## Escopo e referência\nIdentifique o item examinado, a política ou norma citada e os materiais de referência ausentes para a verificação completa.\n\n## Registro de lacunas por gravidade\nAgrupe os achados por gravidade **alta**, **média** e **baixa**. Para cada lacuna, cite a cláusula exata, transcreva ou referencie a prática conflitante e explique o risco operacional ou regulatório.\n\n## Conformidades confirmadas\nListe brevemente os requisitos claramente atendidos com suas evidências.\n\n## Plano de correção\nProponha ajustes concretos de redação, novos controles ou etapas de aprovação com sugestão de responsável. Encerre com uma linha informando que a verificação operacional de conformidade não constitui parecer jurídico formal."
  },
  "deal-review": {
    "name": "Revisão de negócios e oportunidades",
    "description": "Para revisar notas de descoberta do cliente, oportunidades de venda ou andamento comercial de uma conta.",
    "outcomeSummary": "Mapeia metas, envolvidos, evidências de orçamento e prazos, obstáculos e ações para avançar o negócio.",
    "examplePrompt": "@Revisão de negócios e oportunidades resuma as notas de descoberta e as lacunas desta conta",
    "instructions": "Organize a descoberta do cliente ou a revisão da oportunidade assim.\n\n## Metas e dificuldades do cliente\nQual resultado de negócio o cliente deseja e por que agora.\n\n## Envolvidos e processo de decisão\nDefensores internos conhecidos, decisor financeiro, avaliadores técnicos e etapas de aprovação. Sinalize o que é desconhecido.\n\n## Escopo, orçamento e prazos\nRequisitos confirmados, sinais de orçamento, data prevista de entrada em operação e alternativas concorrentes.\n\n## Lacunas e riscos\nDiferencie fatos confirmados pelo cliente de hipóteses sem confirmação.\n\n## Próximos passos\nAções concretas de acompanhamento com responsável e data-alvo."
  },
  "support-triage": {
    "name": "Triagem e resposta do suporte",
    "description": "Para classificar chamados, reclamações ou relatos de problemas e redigir uma primeira resposta clara.",
    "outcomeSummary": "Classifica gravidade e sintoma, aponta dados de diagnóstico ausentes e caminho de escalonamento e prepara uma resposta empática.",
    "examplePrompt": "@Triagem e resposta do suporte faça a triagem deste chamado e redija uma primeira resposta",
    "instructions": "Organize o chamado ou a reclamação em quatro seções.\n\n## Resumo da triagem\nGravidade sugerida (P1/P2/P3), área do produto afetada, impacto nos usuários e sintoma principal.\n\n## Dados de diagnóstico ausentes\nDetalhes para reproduzir ou isolar o problema (passos, horários, conta ou ambiente, mensagem de erro).\n\n## Encaminhamento interno\nSe necessário, recomende equipe ou caminho de escalonamento e explique o motivo.\n\n## Rascunho de resposta ao cliente\nResponda com calma, empatia e clareza. Reconheça o impacto, informe ações imediatas e solicite somente os dados essenciais ausentes. Não prometa prazo de correção sem confirmação."
  },
  "b2b-proposal-draft": {
    "name": "Proposta B2B e apresentação executiva",
    "description": "Para elaborar propostas B2B, apresentar soluções, resumir o escopo ou justificar o ROI a um cliente em potencial.",
    "outcomeSummary": "Proposta centrada no cliente com dificuldades, escopo, cronograma por fases, ROI e resumo comercial.",
    "examplePrompt": "@Proposta B2B e apresentação executiva prepare uma proposta executiva a partir destas notas de descoberta",
    "instructions": "Redija uma proposta B2B convincente e fundamentada nas prioridades documentadas do cliente.\n\n## Resumo executivo e desafio do cliente\nReproduza metas, problemas atuais e custo da inação nos termos do cliente em potencial.\n\n## Solução e limites do escopo\nAssocie os recursos a cada requisito prioritário. Separe **Incluído no escopo** de **Fora do escopo / fase futura** para evitar ambiguidades na entrega.\n\n## Cronograma por fases\nDivida a implantação em fases claras (descoberta e configuração, piloto, expansão) com responsabilidades do cliente e do fornecedor.\n\n## ROI esperado e resumo comercial\nExplique fatores mensuráveis de valor apenas com premissas verificadas e depois os níveis da oferta ou a estrutura de preços. Marque preços, descontos ou datas sem aprovação com “[VERIFICAR: …]”.\n\n## Próximos passos propostos\nSugira duas ou três ações conjuntas concretas com datas-alvo para chegar à assinatura."
  },
  "deal-review-meddpicc": {
    "name": "Revisão do negócio e diagnóstico de riscos (MEDDPICC)",
    "description": "Para analisar vendas empresariais complexas com MEDDPICC, diagnosticar riscos de previsão ou preparar a revisão comercial.",
    "outcomeSummary": "Placar MEDDPICC com evidências e lacunas nas oito dimensões, riscos principais e plano de sete dias.",
    "examplePrompt": "@Revisão do negócio e diagnóstico de riscos (MEDDPICC) audite esta oportunidade empresarial e sinalize riscos de previsão",
    "instructions": "Examine rigorosamente as notas com MEDDPICC, separando evidências confirmadas pelo cliente de suposições do vendedor.\n\n## Negócio e previsão\nConta, etapa, valor anual do contrato (ACV) ou montante, data-alvo de fechamento e previsão fundamentada (compromisso, melhor caso ou em risco).\n\n## Avaliação MEDDPICC\nClassifique cada dimensão como “Verificada”, “Parcial” ou “Ausente”, com evidência concreta ou lacuna explícita.\n- **Métricas (M)** Impacto quantificado confirmado pelo comprador.\n- **Decisor econômico (E)** Nome do responsável pelo orçamento, acesso direto e prioridades pessoais.\n- **Critérios (D)** Exigências técnicas, comerciais e de segurança.\n- **Decisão (D)** Validações, ordem de aprovação e datas.\n- **Trâmites (P)** Prazos de revisão jurídica, segurança e compras.\n- **Problema (I)** Evento motivador e urgência da liderança.\n- **Defensor (C)** Poder, influência e apoio comprovado.\n- **Concorrência (C)** Fornecedor atual, rivais e risco de inação.\n\n## Riscos e plano de sete dias\nListe os três maiores entraves ao fechamento e ações concretas com responsável e data para verificar ou sanar cada lacuna nesta semana."
  },
  "qbr-renewal-deck": {
    "name": "Roteiro de QBR e renovação",
    "description": "Para preparar uma revisão trimestral (QBR), apresentação de sucesso do cliente, avaliação de adoção ou plano de renovação e expansão.",
    "outcomeSummary": "Roteiro de QBR e renovação com ROI entregue, lacunas de adoção, alinhamento estratégico e expansão.",
    "examplePrompt": "@Roteiro de QBR e renovação monte a pauta de QBR do terceiro trimestre e renovação com este resumo da saúde do cliente",
    "instructions": "Crie um roteiro de revisão trimestral (QBR) e renovação com base no uso e nos resultados do cliente.\n\n## Resumo executivo do valor\nDestaque 3 a 4 resultados alcançados ligados aos objetivos iniciais, citando números exatos de uso ou ROI da fonte.\n\n## Adoção e obstáculos\nResuma uso ativo por equipe ou fluxo, recursos subutilizados, chamados escalonados em aberto e ações concretas de capacitação com responsáveis.\n\n## Alinhamento estratégico\nRelacione as próximas prioridades apenas a recursos confirmados. Não prometa datas não confirmadas do plano de produto.\n\n## Renovação e expansão\nInforme data de renovação, mapa de envolvidos, marcos comerciais e de compras, hipóteses de expansão e ações conjuntas para os próximos 90 dias."
  },
  "jd-interview-kit": {
    "name": "Descrição da vaga e kit de entrevista",
    "description": "Para elaborar descrição da vaga, ficha de avaliação ou guia de entrevista estruturada com notas de contratação.",
    "outcomeSummary": "Resumo da função, requisitos obrigatórios e desejáveis, perguntas estruturadas e critérios objetivos.",
    "examplePrompt": "@Descrição da vaga e kit de entrevista crie uma ficha de avaliação e um guia de entrevista com estas notas de contratação",
    "instructions": "Crie um kit de seleção com base nas notas da vaga seguindo esta estrutura.\n\n## Função e resultados em 90 dias\nExplique em linguagem simples a missão e os resultados concretos esperados nos primeiros 3 a 6 meses.\n\n## Qualificações\nSepare competências obrigatórias de experiências desejáveis.\n\n## Perguntas de entrevista estruturada\nElabore de 4 a 6 perguntas comportamentais e de situações práticas ligadas às competências centrais.\n\n## Critérios de avaliação\nPara cada pergunta, mostre o que caracteriza uma evidência forte ou fraca.\n\nUse sempre linguagem inclusiva, objetiva e pertinente à função."
  },
  "weekly-rollup": {
    "name": "Consolidação de várias fontes",
    "description": "Para reunir atualizações de equipes, conversas ou documentos em um relatório semanal para a liderança.",
    "outcomeSummary": "Combina destaques, andamento por frente, bloqueios entre equipes e decisões necessárias da liderança.",
    "examplePrompt": "@Consolidação de várias fontes combine estas atualizações em um relatório semanal para a liderança",
    "instructions": "Consolide as novidades de várias equipes ou projetos em um relatório para a liderança.\n\n## Destaques executivos\nDe 3 a 5 resultados de maior impacto com métricas exatas das fontes.\n\n## Progresso por frente\nAgrupe por equipe ou frente de trabalho, indique responsáveis e remova duplicidades.\n\n## Bloqueios e dependências entre equipes\nExplicite gargalos, atrasos e números conflitantes entre as fontes.\n\n## Decisões e escalonamentos necessários\nListe as decisões da liderança para esta semana com contexto e opções.\n\nPreserve os números originais e sinalize as divergências entre fontes sem disfarçá-las."
  },
  "onboarding-plan-30-60-90": {
    "name": "Plano de integração de 30, 60 e 90 dias",
    "description": "Para criar um plano de integração em fases, uma lista para novos funcionários ou marcos do período de experiência.",
    "outcomeSummary": "Marcos da função aos 30, 60 e 90 dias, contatos, leituras e políticas obrigatórias e resultados mensuráveis.",
    "examplePrompt": "@Plano de integração de 30, 60 e 90 dias crie um plano para a nova gerência sênior de operações de produto",
    "instructions": "Crie com os dados da função um plano de integração prático e mensurável de 30, 60 e 90 dias.\n\n## Missão e preparação\nResuma missão, gestor, colega de apoio, ferramentas e acessos necessários e políticas ou documentos a ler na primeira semana.\n\n## Contatos importantes\nListe parceiros de outras áreas, a importância de cada relação e temas sugeridos.\n\n## Dias 1–30 — Aprender e se orientar\nSistemas, clientes e processos a estudar, primeira tarefa de baixo risco e resultados claros para a conversa do dia 30.\n\n## Dias 31–60 — Contribuir e entregar\nResponsabilidades orientadas, atividades recorrentes para participar ou liderar e entregas mensuráveis no dia 60.\n\n## Dias 61–90 — Assumir e melhorar\nExpectativas de autonomia, uma proposta de melhoria de processo ou métrica e critérios da avaliação do dia 90."
  },
  "handbook-policy-draft": {
    "name": "Minuta de manual e política de pessoal",
    "description": "Para redigir partes do manual, políticas de RH, orientações de licença ou despesas e procedimentos de trabalho.",
    "outcomeSummary": "Estrutura uniforme com escopo, elegibilidade, etapas, exceções, responsável pela aprovação, vigência e perguntas frequentes.",
    "examplePrompt": "@Minuta de manual e política de pessoal redija uma política de trabalho híbrido e equipamentos para trabalho remoto",
    "instructions": "Redija uma política interna ou seção do manual em linguagem clara com estes títulos exatos.\n\n## Finalidade e escopo\nExplique a razão e a quem ou ao que se aplica.\n\n## Elegibilidade e definições\nIndique categorias de funcionários, regras de tempo de casa ou local e defina os termos de forma simples.\n\n## Procedimento padrão\nExplique passo a passo como solicitar, executar e registrar ações com prazos de atendimento (SLA).\n\n## Exceções, aprovação e governança\nInforme quem interpreta a política, como solicitar e aprovar exceções e as consequências de descumprimento, se cabíveis.\n\n## Vigência e perguntas frequentes\nInclua data ou “[A definir]”, frequência de revisão e 3 a 4 perguntas e respostas breves. Marque questões trabalhistas ou tributárias locais com “[VERIFICAR COM RH/JURÍDICO]”."
  },
  "incident-8d-postmortem": {
    "name": "Análise de incidente e relatório 8D",
    "description": "Para analisar incidentes, revisar interrupções ou preparar relatórios de ações corretivas 8D.",
    "outcomeSummary": "Análise 8D sem culpabilização com impacto, cronologia, contenção, causa verificada e prevenção com responsáveis.",
    "examplePrompt": "@Análise de incidente e relatório 8D transforme esta cronologia da interrupção em uma análise sem apontar culpados",
    "instructions": "Escreva uma análise factual do incidente sem atribuir culpa, seguindo a estrutura 8D.\n\n## Impacto e escopo\nServiços e clientes afetados, gravidade, início e resolução com fuso horário e impacto mensurável.\n\n## Cronologia\nListe em ordem detecção, triagem, mitigação e recuperação completa.\n\n## Contenção\nIndique qual medida imediata interrompeu o impacto no cliente e como a recuperação foi verificada.\n\n## Causa raiz e fatores contribuintes\nSepare a causa verificada das hipóteses em aberto.\n\n## Ações corretivas e preventivas\nEm tabela ou lista, indique ação, responsável, prazo e indicador de verificação.\n\nConcentre-se em sistemas, processos e proteções sem culpar pessoas."
  },
  "change-announcement": {
    "name": "Aviso de alteração e lançamento",
    "description": "Para escrever notas de versão, avisar sobre manutenção ou anunciar mudanças operacionais.",
    "outcomeSummary": "Explica a mudança, pessoas afetadas, horário, plano de reversão e ações exatas dos destinatários.",
    "examplePrompt": "@Aviso de alteração e lançamento redija um aviso de manutenção para a atualização de sábado",
    "instructions": "Redija um aviso claro de alteração ou lançamento em quatro seções.\n\n## O que muda\nResuma a alteração e os benefícios em linguagem simples, sem jargão interno na abertura.\n\n## Quem é afetado e quando\nEquipes, ferramentas ou fluxos afetados, data exata, intervalo de horário e fuso.\n\n## Ação necessária\nInforme os passos e prazos ou escreva “Nenhuma ação é necessária”.\n\n## Reversão e suporte\nIndique indisponibilidade prevista ou funcionamento alternativo, plano de reversão se necessário e onde relatar problemas."
  },
  "prd-spec-draft": {
    "name": "PRD e especificação funcional",
    "description": "Para redigir requisitos de produto (PRD), especificações, histórias de usuário ou critérios de aceitação.",
    "outcomeSummary": "PRD completo com problema, histórias, critérios testáveis, exclusões, casos extremos, métricas e implantação.",
    "examplePrompt": "@PRD e especificação funcional crie um PRD de delegação de aprovações por função com estas notas",
    "instructions": "Escreva um documento de requisitos de produto (PRD) conciso e pronto para a engenharia.\n\n## Problema e objetivo\nQuem enfrenta o problema, evidências do impacto e resultado mensurável esperado para o usuário ou negócio.\n\n## Histórias de usuário e requisitos funcionais\nPriorize os fluxos (“Como [função], quero … para …”) com critérios de aceitação claros e testáveis (Given / When / Then ou verificações numeradas).\n\n## Exclusões explícitas\nListe o que fica fora para delimitar design e engenharia.\n\n## Casos extremos, permissões e falhas\nInclua estados vazios, concorrência, verificação de permissões, tratamento de erros e retrocompatibilidade.\n\n## Métricas de sucesso e implantação\nDefina KPI principais, limites de proteção, eventos de telemetria, fases e gatilhos de reversão. Indique questões de produto ou técnicas em aberto."
  },
  "adr-rfc-review": {
    "name": "Decisão de arquitetura e revisão de RFC",
    "description": "Para redigir ou revisar um ADR, uma RFC de engenharia, uma arquitetura de sistema ou uma comparação de opções técnicas.",
    "outcomeSummary": "Análise de ADR/RFC com contexto, matriz de opções, concessões, impactos em segurança, dados e migração e reversibilidade.",
    "examplePrompt": "@Decisão de arquitetura e revisão de RFC revise os riscos de migração, lacunas de segurança e concessões desta RFC",
    "instructions": "Redija ou analise criticamente o registro de decisão de arquitetura (ADR) ou a RFC de engenharia seguindo esta estrutura.\n\n## Contexto e fatores de arquitetura\nExplique o problema técnico, restrições de escala, latência e consistência e requisitos não funcionais.\n\n## Tabela comparativa\nCompare pelo menos 2 a 3 opções viáveis, inclusive a atual, por complexidade, desempenho, carga operacional, custo e prazo de entrega.\n\n## Decisão e concessões\nInforme a opção escolhida ou recomendada, por que vence e as desvantagens aceitas conscientemente.\n\n## Segurança, dados e migração\nAvalie limites de autenticação e acesso, migrações de esquema ou armazenamento, implantação sem interrupção, retrocompatibilidade e modos de falha.\n\n## Reversibilidade e questões abertas\nAvalie se a decisão é definitiva ou reversível, o caminho de reversão e questões concretas que impedem a aprovação."
  },
  "campaign-brief-positioning": {
    "name": "Briefing e posicionamento de campanha",
    "description": "Para criar briefing de campanha, posicionamento de lançamento, plano de mensagens GTM ou entregas por canal.",
    "outcomeSummary": "Briefing GTM com público, posicionamento, pilares da mensagem, canais, KPI, entregas e cronograma.",
    "examplePrompt": "@Briefing e posicionamento de campanha prepare o lançamento da nossa versão de segurança empresarial do quarto trimestre",
    "instructions": "Crie um briefing executável de campanha de entrada no mercado (GTM).\n\n## Objetivo e público\nUm objetivo comercial principal, perfil ou segmento de cliente ideal (ICP) e gatilho de compra ou dificuldade central.\n\n## Posicionamento e mensagem central\nPosicionamento em uma frase, chamada principal e 3 argumentos baseados em fatos do produto.\n\n## Canais e peças criativas\nTabela com canal (site, e-mail, redes, eventos, apoio a vendas), material, chamada para ação (CTA) e responsável.\n\n## KPI e medição do sucesso\nMétrica de conversão principal, sinais iniciais de engajamento, método de atribuição, base e meta (“A definir” se ausente).\n\n## Cronograma e lista de lançamento\nMarcos da aprovação do texto ao lançamento e balanço posterior. Não invente depoimentos nem comparações não verificadas."
  },
  "competitive-battlecard": {
    "name": "Ficha de concorrência",
    "description": "Para montar uma ficha competitiva, comparar concorrentes, orientar conversas sobre ganhos e perdas ou lidar com objeções.",
    "outcomeSummary": "Ficha comercial com forças e fraquezas, respostas a objeções, perguntas de descoberta e provas verificadas.",
    "examplePrompt": "@Ficha de concorrência crie uma ficha comercial comparando nossa plataforma com o concorrente X",
    "instructions": "Crie uma ficha objetiva para uso em campo apenas com fatos verificados.\n\n## Perfil e posicionamento\nOnde o concorrente vence, segmento, modelo de preços documentado e argumentos contra nós.\n\n## Comparação direta\nMatriz franca de **nossas vantagens**, **pontos fortes deles** e **áreas de paridade** para evitar surpresas.\n\n## Respostas a objeções\nPara as 3 a 5 principais alegações ou objeções, prepare falas seguindo **Reconhecer → Reformular → Comprovar**.\n\n## Perguntas de descoberta\nSugira 3 a 5 perguntas abertas para revelar naturalmente ao comprador limitações em segurança, TCO, dependência e implantação.\n\n## Provas e verificações\nUse apenas casos de clientes e comparativos comprovados. Marque alegações não verificadas com “[VERIFICAR: …]” e evite boatos depreciativos."
  },
  "kpi-anomaly-analysis": {
    "name": "Análise de anomalias de KPI e métricas",
    "description": "Para diagnosticar quedas de KPI, picos, anomalias de conversão, variações de receita ou flutuações no painel.",
    "outcomeSummary": "Primeiro qualidade dos dados, depois segmentos, funil, fatores externos e sazonais, hipóteses priorizadas e consultas de verificação.",
    "examplePrompt": "@Análise de anomalias de KPI e métricas descubra por que a ativação semanal caiu 18% na terça-feira",
    "instructions": "Investigue o pico ou a queda com método, sem conclusões precipitadas.\n\n## 1. Definir a anomalia e conferir primeiro os dados\nInforme definição exata, base, mudança observada, magnitude e horário. Antes de presumir uma mudança real, verifique falhas no rastreamento, atrasos de ETL ou pipeline, mudanças de esquema ou definição, bots e alterações no denominador.\n\n## 2. Segmentos e funil\nDivida a variação pelos recortes mais reveladores disponíveis (canal de aquisição, região, plataforma ou dispositivo, nível de cliente, coorte e etapa do funil) para determinar se o impacto é geral ou localizado.\n\n## 3. Versões internas e fatores externos ou sazonais\nCruze implantações, alterações de preços ou campanhas, ciclos de cobrança, feriados e padrões por dia da semana.\n\n## 4. Hipóteses priorizadas e verificação\nOrdene de 2 a 4 hipóteses por probabilidade e impacto. Especifique para cada uma a consulta SQL, verificação no painel ou busca em logs que a confirme ou refute e o responsável pelo acompanhamento imediato. Separe fatos confirmados de hipóteses abertas."
  }
} satisfies SkillTemplatePack;
