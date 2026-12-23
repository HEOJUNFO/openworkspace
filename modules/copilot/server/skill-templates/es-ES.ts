import type { SkillTemplatePack } from "../skill-templates.ts";

export default {
  "project-summary": {
    "name": "Resumen del proyecto",
    "description": "Cuando se solicita un resumen del estado, los avances, los riesgos o los próximos pasos de un proyecto.",
    "outcomeSummary": "Informe de cuatro apartados fijos sobre estado, trabajo terminado, próximos pasos con responsables y fechas, y riesgos y decisiones.",
    "examplePrompt": "@Resumen del proyecto resume los avances de esta semana",
    "instructions": "Resume el proyecto con estos cuatro títulos exactos.\n\n## Estado\nIndica en una línea si va según lo previsto, corre peligro o se desvía del plan y por qué.\n\n## Trabajo terminado\nEnumera brevemente las tareas completadas desde la última actualización.\n\n## Próximos pasos\nEnumera los próximos hitos con el responsable y la fecha prevista de cada uno si constan en la fuente. Si faltan datos, escribe «Por determinar» sin hacer suposiciones.\n\n## Riesgos y decisiones pendientes\nEnumera los riesgos o decisiones y quién debe opinar. Si no hay ninguno, escribe «Ninguno».\n\nConserva literalmente todos los nombres, números y fechas. Omite lo que no esté respaldado por la fuente."
  },
  "meeting-actions": {
    "name": "Acta y tareas",
    "description": "Cuando se solicita un acta, un resumen rápido o las tareas de una llamada, unas notas o un hilo.",
    "outcomeSummary": "Decisiones clave, tareas con responsable y fecha límite y cuestiones abiertas, sin inventar hechos.",
    "examplePrompt": "@Acta y tareas extrae las decisiones y tareas de estas notas",
    "instructions": "Convierte las notas, la transcripción o el hilo en un acta clara siguiendo este orden.\n\n## Resumen\nExplica en una o dos frases el tema de la conversación y su resultado principal.\n\n## Decisiones clave\nNumera las decisiones confirmadas. Si no se concretó ninguna, escribe «No constan decisiones».\n\n## Tareas\nUsa viñetas con el formato «[Responsable] — [Acción] (Plazo: [fecha o por determinar])». Asigna solo responsables y fechas explícitos en la fuente.\n\n## Cuestiones abiertas\nIndica las cuestiones sin resolver y los asuntos que aún requieren aportaciones.\n\nConserva exactamente los nombres, cifras y fechas. Nunca inventes compromisos ni hechos ausentes de la fuente."
  },
  "external-reply": {
    "name": "Borrador de respuesta externa",
    "description": "Cuando se pide redactar una respuesta por correo o mensaje para un cliente, socio u otro destinatario externo.",
    "outcomeSummary": "Puntos clave, datos pendientes de verificación interna y un borrador profesional listo para revisar.",
    "examplePrompt": "@Borrador de respuesta externa responde a la pregunta del cliente sobre las fechas de entrega",
    "instructions": "Prepara una respuesta externa para revisión con tres apartados.\n\n## Puntos clave de la respuesta\nResponde a lo que preguntó el destinatario en dos a cuatro puntos breves.\n\n## Verificación interna previa\nEnumera los precios, plazos, SLA, políticas o detalles técnicos que deban confirmarse internamente antes del envío. Si todo está verificado, escribe «Nada pendiente».\n\n## Borrador de respuesta para revisión\nRedacta una respuesta cortés, clara y profesional en el idioma del destinatario. Marca los detalles sin confirmar con «[VERIFICAR: …]» sin hacer suposiciones. No prometas descuentos, condiciones legales ni fechas firmes sin aprobación."
  },
  "shorten-polish": {
    "name": "Acortar y pulir",
    "description": "Cuando se pide acortar, condensar o pulir un texto sin perder datos.",
    "outcomeSummary": "Reduce la longitud a la mitad aproximadamente, conserva hechos, cifras, fechas y tono, y devuelve el texto final directamente.",
    "examplePrompt": "@Acortar y pulir convierte esta actualización en una nota breve y clara",
    "instructions": "Acorta y pule el texto hasta dejarlo en aproximadamente la mitad de su extensión.\n\n- Mantén intactos todos los hechos, nombres, cifras, fechas y compromisos.\n- Respeta el tono y la intención originales del autor.\n- Elimina repeticiones, rodeos, frases de relleno y preámbulos largos.\n- Prioriza las frases cortas y las palabras sencillas y directas.\n\nDevuelve el texto final revisado sin introducción, etiquetas ni comentarios."
  },
  "executive-pyramid-memo": {
    "name": "Nota ejecutiva piramidal (SCQA)",
    "description": "Para redactar notas ejecutivas, informes de decisión SCQA, propuestas para la dirección o recomendaciones de una página.",
    "outcomeSummary": "Nota SCQA de una página que abre con la decisión solicitada e incluye pruebas, riesgos y contrapartidas.",
    "examplePrompt": "@Nota ejecutiva piramidal (SCQA) convierte estos apuntes en un informe de decisión de una página para la dirección",
    "instructions": "Redacta una nota ejecutiva según el principio de la pirámide y el esquema SCQA. Empieza por la respuesta y limita el texto a una página (menos de 400 palabras).\n\n## Decisión solicitada\nIndica en dos frases como máximo la recomendación o decisión concreta, quién debe aprobarla y para qué fecha.\n\n## Contexto (SCQA)\n- **Situación** — Hechos de partida aceptados por todos.\n- **Complicación** — Qué cambió, falló o generó urgencia.\n- **Pregunta** — La única cuestión central que debe resolver la dirección.\n- **Respuesta** — El rumbo recomendado en una frase firme.\n\n## Argumentos principales\nAgrupa las pruebas en tres puntos excluyentes y exhaustivos (MECE). Abre cada punto con la conclusión y añade cifras exactas o hechos de la fuente.\n\n## Riesgos, contrapartidas y alternativas\nIndica la principal renuncia, la mejor alternativa descartada y el motivo, y medidas de mitigación concretas. Marca los indicadores que falten con «[VERIFICAR: …]» sin estimarlos."
  },
  "internal-comms-update": {
    "name": "Anuncio interno y novedades para toda la plantilla",
    "description": "Para redactar anuncios, novedades para la reunión general, noticias de la organización o circulares con preguntas frecuentes.",
    "outcomeSummary": "Titular claro, cambios, personas afectadas, fecha de entrada en vigor, pasos y preguntas frecuentes.",
    "examplePrompt": "@Anuncio interno y novedades para toda la plantilla redacta un anuncio para la reunión general sobre los nuevos objetivos del tercer trimestre",
    "instructions": "Redacta un anuncio interno claro y accesible para la plantilla con esta estructura.\n\n## Titular y resumen\nUn titular breve y dos frases para captar la noticia en diez segundos.\n\n## Qué cambia y por qué\nExplica el cambio sin jerga y vincúlalo con las prioridades de la empresa o del equipo.\n\n## A quién afecta y desde cuándo\nIndica los equipos, sedes o puestos afectados, las fechas exactas de entrada en vigor y los hitos de transición.\n\n## Qué tienes que hacer\nNumera los pasos con plazos y enlaces o responsables. Si no hay tareas, escribe «No tienes que hacer nada».\n\n## Preguntas frecuentes (FAQ)\nResponde con franqueza a entre 3 y 5 dudas prácticas del personal e indica un canal para otras consultas. No inventes fechas ni compromisos sobre políticas."
  },
  "expense-quote-check": {
    "name": "Revisión de gastos y presupuestos",
    "description": "Para detectar errores de cálculo y omisiones en gastos, facturas, ofertas de proveedores o tablas presupuestarias.",
    "outcomeSummary": "Comprueba los cálculos por partida, impuestos, divisas, recibos y condiciones que falten, y enumera anomalías.",
    "examplePrompt": "@Revisión de gastos y presupuestos revisa los cálculos y las condiciones que falten en esta oferta del proveedor",
    "instructions": "Revisa la nota de gastos, factura u oferta del proveedor y organiza los resultados así.\n\n## Totales y cálculos\nComprueba cantidades, precios unitarios, subtotales, descuentos, tipos impositivos, moneda y total general. Cita cifras exactas y señala discrepancias.\n\n## Datos ausentes o dudosos\nSeñala fechas, datos del proveedor, identificadores fiscales, vigencia, condiciones de pago, límites del alcance o justificantes obligatorios que falten.\n\n## Políticas y presupuesto\nDestaca cargos inusuales, partidas duplicadas o sujetas a aprobación.\n\n## Preguntas antes de aprobar\nEnumera brevemente las consultas para el solicitante o proveedor. No modifiques cifras originales sin indicarlo."
  },
  "contract-risk-brief": {
    "name": "Resumen de riesgos contractuales",
    "description": "Para extraer condiciones comerciales y cláusulas de riesgo de un contrato, MSA, SLA o NDA.",
    "outcomeSummary": "Resume condiciones, destaca riesgos de responsabilidad, propiedad intelectual, renovación y resolución, y enumera preguntas para el equipo jurídico.",
    "examplePrompt": "@Resumen de riesgos contractuales destaca las condiciones comerciales clave y los riesgos de este acuerdo",
    "instructions": "Prepara un resumen estructurado para las áreas comercial y jurídica.\n\n## Condiciones comerciales\nPartes, alcance, tarifas, calendario de pagos, duración y mecanismos de renovación.\n\n## Cláusulas de riesgo que revisar\nSeñala cláusulas relevantes citando las secciones exactas cuando sea posible. Incluye límites de responsabilidad, indemnización, titularidad de la propiedad intelectual, confidencialidad y tratamiento de datos, cambios unilaterales, exclusividad y derechos de resolución.\n\n## Preguntas para el equipo jurídico y la contraparte\nOrdena por impacto las solicitudes concretas de modificación o aclaración.\n\nTermina con una línea que indique que se trata de un resumen operativo y no constituye asesoramiento jurídico formal."
  },
  "monthly-close-reconciliation": {
    "name": "Cierre mensual y conciliación",
    "description": "Para preparar el cierre mensual, conciliar el libro mayor, revisar devengos o auditar operaciones intragrupo.",
    "outcomeSummary": "Lista de cierre con devengos, eliminaciones intragrupo, diferencias entre banco y mayor y estado de aprobación.",
    "examplePrompt": "@Cierre mensual y conciliación revisa estas diferencias de fin de mes y las notas de preparación del cierre",
    "instructions": "Audita la documentación de cierre, notas del balance de comprobación u hoja de conciliación según estos apartados.\n\n## Preparación del cierre\nIndica «Listo para aprobar», «Ajustes pendientes» o «Bloqueado», número de asuntos abiertos y resumen de su importancia relativa.\n\n## Controles de conciliación\nVerifica estado y justificantes de 1) devengo y corte de ingresos y gastos, 2) conciliación banco-mayor y compensación de efectivo, 3) cuadre de auxiliares de clientes, proveedores e inmovilizado, 4) saldos y eliminaciones intragrupo, 5) nómina, impuestos y revaloración de divisas.\n\n## Diferencias y asientos de ajuste\nEn una tabla o lista, indica cuenta, diferencia entre mayor y extracto, causa (desfase o error), responsable del asiento propuesto e indicador de materialidad.\n\n## Obstáculos y próximos pasos\nPrioriza lo necesario antes del visto bueno del responsable contable, con responsables y fechas límite. Reproduce las cifras exactas sin alterarlas en silencio."
  },
  "vendor-rfp-comparison": {
    "name": "Comparación de respuestas a RFP y ofertas",
    "description": "Para comparar respuestas a RFP, licitaciones, ofertas de TCO, compromisos de SLA u opciones de compra.",
    "outcomeSummary": "Matriz de TCO normalizado, diferencias comerciales y de SLA, hallazgos de seguridad y puntos de negociación.",
    "examplePrompt": "@Comparación de respuestas a RFP y ofertas compara el TCO a tres años y las diferencias de SLA de estas tres ofertas",
    "instructions": "Evalúa y compara respuestas a RFP u ofertas de proveedores siguiendo estos apartados.\n\n## Matriz de TCO normalizado\nCompara en una tabla con criterios uniformes el primer año, coste total a tres años, implantación y puesta en marcha, excesos de uso, moneda y topes de renovación anual. Marca los costes ausentes como «No divulgado».\n\n## Condiciones comerciales y SLA\nCompara ciclo de facturación, pagos, SLA de disponibilidad y créditos de servicio, niveles de respuesta del soporte, permanencia, salida y portabilidad de datos.\n\n## Carencias de seguridad, privacidad y cumplimiento\nSeñala certificaciones ausentes (SOC 2, ISO 27001), información que falte sobre residencia de datos, DPA y subencargados, o derechos de auditoría ausentes.\n\n## Recomendación y negociación\nClasifica a los finalistas explicando las contrapartidas y enumera entre 3 y 5 peticiones concretas sobre condiciones o alcance para la ronda de oferta final (BAFO)."
  },
  "board-financial-brief": {
    "name": "Comentario financiero para el consejo",
    "description": "Para redactar resúmenes financieros, explicar cambios de ingresos y margen, autonomía de caja o desviaciones presupuestarias.",
    "outcomeSummary": "Informe al consejo sobre cambios de ingresos, margen y autonomía de caja, causas de desviaciones y previsiones.",
    "examplePrompt": "@Comentario financiero para el consejo redacta el comentario financiero del segundo trimestre con estas tablas de resultados y tesorería",
    "instructions": "Redacta un comentario para inversores y consejo basado exclusivamente en las cifras aportadas.\n\n## Panorama financiero\nCompara los datos reales con el plan y el período anterior en una tabla breve o lista de ingresos, margen bruto, gastos operativos, EBITDA/beneficio neto, caja final, consumo mensual y autonomía de caja.\n\n## Variación de ingresos, margen y caja\nExplica los factores positivos y negativos de cada diferencia significativa (volumen, precio y composición, retención y bajas, plantilla, desfases puntuales).\n\n## Previsión actualizada y sensibilidades\nResume los cambios en las perspectivas anuales, los supuestos al alza y a la baja y los indicadores adelantados para el próximo trimestre.\n\n## Comentarios de dirección y solicitudes al consejo\nExpón brevemente las prioridades de asignación de capital, las medidas de mitigación y las aprobaciones formales necesarias. No ocultes diferencias significativas con redondeos ni inventes indicadores ausentes."
  },
  "policy-compliance-check": {
    "name": "Revisión de políticas y brechas de cumplimiento",
    "description": "Para auditar borradores, flujos de trabajo o prácticas según las políticas internas o la normativa.",
    "outcomeSummary": "Contrasta el documento o práctica con los requisitos, ordena las brechas por gravedad y enumera correcciones.",
    "examplePrompt": "@Revisión de políticas y brechas de cumplimiento contrasta este borrador de conservación de datos con nuestra política interna de privacidad",
    "instructions": "Compara el borrador, flujo o práctica con la política interna o el marco normativo citado.\n\n## Alcance y referencia\nIdentifica el elemento revisado, la política o norma de referencia y los materiales que falten para una verificación completa.\n\n## Registro de brechas por gravedad\nAgrupa los hallazgos en gravedad **alta**, **media** y **baja**. Para cada brecha, cita la cláusula exacta, reproduce o referencia la práctica en conflicto y explica el riesgo operativo o normativo.\n\n## Cumplimientos confirmados\nEnumera brevemente los requisitos claramente cumplidos con sus pruebas.\n\n## Plan de corrección\nPropón cambios concretos de redacción, nuevos controles o pasos de aprobación con un responsable sugerido. Cierra con una línea indicando que esta revisión operativa de cumplimiento no constituye asesoramiento jurídico formal."
  },
  "deal-review": {
    "name": "Revisión de negocios y oportunidades",
    "description": "Para revisar notas de descubrimiento, oportunidades comerciales o avances de ventas de una cuenta.",
    "outcomeSummary": "Recoge objetivos, partes interesadas, indicios de presupuesto y plazos, obstáculos y acciones para avanzar la venta.",
    "examplePrompt": "@Revisión de negocios y oportunidades resume las notas de descubrimiento y las lagunas de esta cuenta",
    "instructions": "Organiza la investigación del cliente o la revisión de la oportunidad así.\n\n## Objetivos y problemas del cliente\nQué resultado empresarial busca y por qué ahora.\n\n## Participantes y decisión\nPromotores internos conocidos, responsable del presupuesto, evaluadores técnicos y pasos de aprobación. Indica las incógnitas.\n\n## Alcance, presupuesto y plazos\nRequisitos confirmados, señales de presupuesto, fecha prevista de puesta en marcha y alternativas competidoras.\n\n## Lagunas y riesgos\nDistingue los hechos confirmados por el cliente de las hipótesis sin verificar.\n\n## Próximos pasos\nAcciones concretas de seguimiento con responsable y fecha objetivo."
  },
  "support-triage": {
    "name": "Clasificación y respuesta de soporte",
    "description": "Para clasificar incidencias, quejas o informes de problemas y redactar una primera respuesta clara.",
    "outcomeSummary": "Clasifica gravedad y síntoma, identifica datos de diagnóstico que faltan y vías de escalado y prepara una respuesta empática.",
    "examplePrompt": "@Clasificación y respuesta de soporte clasifica este ticket de cliente y redacta una primera respuesta",
    "instructions": "Clasifica el ticket o la reclamación en cuatro apartados.\n\n## Resumen de clasificación\nGravedad sugerida (P1/P2/P3), área del producto afectada, impacto en usuarios y síntoma principal.\n\n## Datos de diagnóstico que faltan\nDetalles para reproducir o aislar el problema (pasos, marcas de tiempo, cuenta o entorno, mensaje de error).\n\n## Derivación interna\nCuando proceda, recomienda equipo o vía de escalado y explica el motivo.\n\n## Borrador para el cliente\nResponde con calma, empatía y claridad. Reconoce el impacto, indica acciones inmediatas y pide solo los datos imprescindibles que falten. No prometas plazos de solución sin confirmar."
  },
  "b2b-proposal-draft": {
    "name": "Propuesta B2B y presentación ejecutiva",
    "description": "Para redactar ofertas B2B, presentar soluciones, resumir el alcance o justificar el ROI ante un cliente potencial.",
    "outcomeSummary": "Propuesta centrada en el cliente con problemas, alcance, calendario por fases, ROI y resumen comercial.",
    "examplePrompt": "@Propuesta B2B y presentación ejecutiva prepara una propuesta ejecutiva con estas notas de descubrimiento",
    "instructions": "Redacta una propuesta B2B convincente y fundada en las prioridades documentadas del cliente.\n\n## Resumen ejecutivo y reto del cliente\nDescribe objetivos, problemas actuales y coste de no actuar con las palabras del cliente potencial.\n\n## Solución y límites del alcance\nVincula cada requisito prioritario con las capacidades. Distingue **Incluido** de **Excluido / fase futura** para evitar ambigüedades en la entrega.\n\n## Calendario por fases\nDivide la implantación en etapas claras (análisis y configuración, piloto, despliegue) con responsabilidades del cliente y proveedor.\n\n## ROI previsto y resumen comercial\nExpón fuentes de valor medible solo con supuestos verificados y luego niveles de oferta o estructura de precios. Marca precios, descuentos o fechas sin aprobar con «[VERIFICAR: …]».\n\n## Próximos pasos propuestos\nPropón dos o tres acciones conjuntas concretas con fechas objetivo para llegar a la firma."
  },
  "deal-review-meddpicc": {
    "name": "Revisión de oportunidad y diagnóstico de riesgos (MEDDPICC)",
    "description": "Para evaluar ventas empresariales complejas con MEDDPICC, detectar riesgos de previsión o preparar una revisión comercial.",
    "outcomeSummary": "Ficha MEDDPICC de pruebas y lagunas en ocho dimensiones, riesgos principales y plan de siete días.",
    "examplePrompt": "@Revisión de oportunidad y diagnóstico de riesgos (MEDDPICC) audita esta oportunidad empresarial y señala riesgos de previsión",
    "instructions": "Examina las notas con rigor según MEDDPICC y separa las pruebas del cliente de las suposiciones comerciales.\n\n## Resumen y previsión\nCuenta, fase, valor anual del contrato (ACV) o importe, fecha objetivo de cierre y previsión fundada (comprometida, optimista o en riesgo).\n\n## Ficha MEDDPICC\nCalifica cada dimensión como «Verificada», «Parcial» o «Ausente» con pruebas concretas o una laguna explícita.\n- **Métricas (M)** Impacto cuantificado confirmado por el comprador.\n- **Decisor económico (E)** Nombre del titular del presupuesto, acceso directo y prioridades personales.\n- **Criterios (D)** Requisitos técnicos, comerciales y de seguridad.\n- **Decisión (D)** Validaciones, orden de aprobación y fechas.\n- **Trámites (P)** Calendario jurídico, de seguridad y compras.\n- **Problema (I)** Hecho desencadenante y urgencia directiva.\n- **Promotor (C)** Poder, influencia y apoyo demostrado.\n- **Competencia (C)** Proveedor actual, rivales y riesgo de inacción.\n\n## Riesgos y plan de siete días\nEnumera los tres mayores obstáculos y acciones concretas con responsable y fecha para verificar o cerrar cada brecha esta semana."
  },
  "qbr-renewal-deck": {
    "name": "Esquema de QBR y renovación",
    "description": "Para preparar una revisión trimestral (QBR), presentación de éxito del cliente, análisis de adopción o plan de renovación y ampliación.",
    "outcomeSummary": "Esquema de QBR y renovación con ROI logrado, brechas de adopción, ajuste a la hoja de ruta y ampliación.",
    "examplePrompt": "@Esquema de QBR y renovación prepara la agenda de QBR del tercer trimestre y renovación con este resumen del cliente",
    "instructions": "Prepara un esquema de revisión trimestral (QBR) y renovación según el uso y los resultados del cliente.\n\n## Resumen ejecutivo del valor\nDestaca de 3 a 4 resultados logrados según los objetivos iniciales y cita cifras exactas de uso o ROI de la fuente.\n\n## Adopción y obstáculos\nResume el uso activo por equipo o flujo, funciones infrautilizadas, incidencias escaladas pendientes y acciones concretas de capacitación con responsables.\n\n## Ajuste a la hoja de ruta\nVincula las próximas prioridades solo a capacidades confirmadas del producto. No prometas fechas sin confirmar.\n\n## Renovación y ampliación\nIndica fecha de renovación, mapa de participantes, hitos comerciales y de compras, hipótesis de ampliación y acciones conjuntas para los próximos 90 días."
  },
  "jd-interview-kit": {
    "name": "Descripción del puesto y kit de entrevista",
    "description": "Para redactar una descripción del puesto, ficha de evaluación o guía de entrevista estructurada a partir de notas de selección.",
    "outcomeSummary": "Resumen del puesto, requisitos imprescindibles y deseables, preguntas estructuradas y criterios objetivos.",
    "examplePrompt": "@Descripción del puesto y kit de entrevista prepara una ficha de evaluación y guía de entrevista con estas notas de selección",
    "instructions": "Crea material de selección con las notas del puesto y este esquema.\n\n## Resumen y resultados a 90 días\nExplica con sencillez la misión y los resultados concretos esperados en los primeros 3 a 6 meses.\n\n## Requisitos\nSepara las capacidades imprescindibles de la experiencia deseable.\n\n## Preguntas de entrevista estructurada\nFormula entre 4 y 6 preguntas de comportamiento y situaciones prácticas vinculadas a las competencias clave.\n\n## Rúbrica de evaluación\nIndica para cada pregunta qué constituye una prueba sólida o débil.\n\nUsa siempre lenguaje inclusivo, objetivo y relacionado con el puesto."
  },
  "weekly-rollup": {
    "name": "Resumen de varias fuentes",
    "description": "Para reunir novedades de equipos, hilos de chat o documentos en un informe semanal para la dirección.",
    "outcomeSummary": "Integra logros, avances por línea de trabajo, bloqueos entre equipos y decisiones necesarias.",
    "examplePrompt": "@Resumen de varias fuentes combina estas novedades en un informe semanal para la dirección",
    "instructions": "Reúne novedades de equipos o proyectos en un único informe para la dirección.\n\n## Resultados destacados\nEntre 3 y 5 resultados de mayor impacto con métricas exactas de las fuentes.\n\n## Progreso por línea de trabajo\nAgrupa por equipo o línea de trabajo, indica responsables y elimina duplicados.\n\n## Bloqueos y dependencias entre equipos\nIndica explícitamente cuellos de botella, retrasos y cifras contradictorias.\n\n## Decisiones y asuntos que elevar\nEnumera decisiones de la dirección para esta semana con contexto y opciones.\n\nMantén las cifras originales y señala las diferencias entre fuentes sin disimularlas."
  },
  "onboarding-plan-30-60-90": {
    "name": "Plan de incorporación de 30, 60 y 90 días",
    "description": "Para crear un plan de incorporación por fases, una lista para nuevas contrataciones o hitos del período de prueba.",
    "outcomeSummary": "Hitos del puesto a 30, 60 y 90 días, mapa de contactos, lecturas y políticas obligatorias y resultados medibles.",
    "examplePrompt": "@Plan de incorporación de 30, 60 y 90 días prepara un plan para la nueva responsable sénior de operaciones de producto",
    "instructions": "Crea con los datos del puesto un plan de incorporación práctico y medible de 30, 60 y 90 días.\n\n## Misión y preparativos\nResume misión, responsable, persona de apoyo, herramientas y accesos y políticas o documentos que leer la primera semana.\n\n## Contactos clave\nEnumera colaboradores de otras áreas, por qué importa cada relación y temas de conversación.\n\n## Días 1–30 — Aprender y orientarse\nSistemas, clientes y procesos a estudiar, primera tarea de bajo riesgo y resultados concretos de la revisión del día 30.\n\n## Días 31–60 — Contribuir y entregar\nResponsabilidades supervisadas, actividades periódicas en las que participar o dirigir y entregables medibles del día 60.\n\n## Días 61–90 — Asumir y mejorar\nResponsabilidades autónomas, una mejora de proceso o métrica que proponer y criterios de revisión del día 90."
  },
  "handbook-policy-draft": {
    "name": "Borrador de manual y política de personal",
    "description": "Para redactar apartados del manual, políticas de RR. HH., guías de permisos o gastos y procedimientos laborales.",
    "outcomeSummary": "Estructura común con alcance, requisitos, pasos, excepciones, responsable de aprobación, vigencia y preguntas frecuentes.",
    "examplePrompt": "@Borrador de manual y política de personal redacta una política de trabajo híbrido y equipos para teletrabajo",
    "instructions": "Redacta una política interna o apartado del manual con lenguaje sencillo y estos títulos exactos.\n\n## Finalidad y alcance\nExplica su motivo y a quién o qué se aplica.\n\n## Requisitos y definiciones\nEspecifica categorías de personal, reglas de antigüedad o ubicación y define los términos con claridad.\n\n## Procedimiento estándar\nDetalla cómo solicitar, ejecutar y registrar acciones paso a paso, con plazos de gestión (SLA).\n\n## Excepciones, aprobación y gobernanza\nIndica quién interpreta la política, cómo se solicitan y aprueban excepciones y las consecuencias del incumplimiento cuando proceda.\n\n## Entrada en vigor y preguntas frecuentes\nIndica fecha o «[Por determinar]», frecuencia de revisión y entre 3 y 4 preguntas con respuestas breves. Marca asuntos laborales o fiscales de cada jurisdicción con «[VERIFICAR CON RR. HH./ASESORÍA JURÍDICA]»."
  },
  "incident-8d-postmortem": {
    "name": "Análisis de incidentes e informe 8D",
    "description": "Para analizar incidentes, revisar interrupciones o preparar un informe de medidas correctivas 8D.",
    "outcomeSummary": "Análisis 8D sin culpas con impacto, cronología, contención, causa verificada y prevención con responsables.",
    "examplePrompt": "@Análisis de incidentes e informe 8D convierte esta cronología de la interrupción en un análisis sin culpas",
    "instructions": "Redacta un análisis del incidente con hechos y sin culpar a nadie, según el método 8D.\n\n## Impacto y alcance\nServicios y clientes afectados, gravedad, inicio y resolución con zona horaria e impacto medible.\n\n## Cronología\nEnumera en orden detección, clasificación, mitigación y recuperación total.\n\n## Contención\nIndica la acción inmediata que detuvo el impacto al cliente y cómo se verificó la recuperación.\n\n## Causa raíz y factores contribuyentes\nDistingue claramente la causa verificada de las hipótesis abiertas.\n\n## Acciones correctivas y preventivas\nEn tabla o lista, incluye acción, responsable, fecha límite e indicador de verificación.\n\nCéntrate en sistemas, procesos y salvaguardas, sin culpar a personas."
  },
  "change-announcement": {
    "name": "Aviso de cambios y versiones",
    "description": "Para redactar notas de versión, avisos de mantenimiento o anuncios de cambios operativos.",
    "outcomeSummary": "Explica el cambio, afectados, horario, plan de reversión y acciones exactas de los destinatarios.",
    "examplePrompt": "@Aviso de cambios y versiones redacta un aviso de mantenimiento para la actualización del sábado",
    "instructions": "Redacta un aviso claro de cambio o lanzamiento en cuatro apartados.\n\n## Qué cambia\nResume el cambio y sus ventajas en lenguaje sencillo, sin jerga interna al inicio.\n\n## A quién afecta y cuándo\nEquipos, herramientas o flujos afectados, fecha exacta, franja horaria y zona horaria.\n\n## Acción requerida\nIndica los pasos y plazos o escribe «No se requiere ninguna acción».\n\n## Reversión y soporte\nIndica la interrupción prevista o el funcionamiento alternativo, el plan de reversión si hace falta y dónde comunicar problemas."
  },
  "prd-spec-draft": {
    "name": "PRD y especificación funcional",
    "description": "Para redactar requisitos de producto (PRD), especificaciones, historias de usuario o criterios de aceptación.",
    "outcomeSummary": "PRD completo con problema, historias, criterios verificables, exclusiones, casos límite, métricas y despliegue.",
    "examplePrompt": "@PRD y especificación funcional redacta un PRD de delegación de aprobaciones por rol con estas notas",
    "instructions": "Redacta un documento de requisitos de producto (PRD) conciso y listo para ingeniería.\n\n## Problema y objetivo\nQuién tiene el problema, pruebas del impacto y resultado medible de usuario o negocio que se busca.\n\n## Historias y requisitos funcionales\nPrioriza los flujos («Como [rol], quiero … para …») con criterios de aceptación inequívocos y verificables (Given / When / Then o comprobaciones numeradas).\n\n## Exclusiones explícitas\nEnumera lo que queda fuera para delimitar diseño e ingeniería.\n\n## Casos límite, permisos y fallos\nIncluye estados vacíos, concurrencia, verificación de permisos, gestión de errores y compatibilidad con versiones anteriores.\n\n## Métricas de éxito y despliegue\nDefine KPI principales, límites de seguridad, eventos de telemetría, fases y condiciones de reversión. Señala las dudas de producto y técnicas pendientes."
  },
  "adr-rfc-review": {
    "name": "Decisión de arquitectura y revisión de RFC",
    "description": "Para redactar o revisar un ADR, una RFC técnica, un diseño de arquitectura o una comparación de alternativas técnicas.",
    "outcomeSummary": "Análisis de ADR/RFC con contexto, matriz de opciones, contrapartidas, seguridad, datos, migración y reversibilidad.",
    "examplePrompt": "@Decisión de arquitectura y revisión de RFC revisa los riesgos de migración, carencias de seguridad y contrapartidas de esta RFC",
    "instructions": "Redacta o revisa críticamente el registro de decisión de arquitectura (ADR) o la RFC técnica con este esquema.\n\n## Contexto y factores de arquitectura\nExpón el problema, límites de escala, latencia y coherencia, y requisitos no funcionales.\n\n## Tabla comparativa\nCompara al menos 2 o 3 opciones viables, incluida la situación actual, por complejidad, rendimiento, carga operativa, coste y plazo.\n\n## Decisión y contrapartidas\nIndica la opción elegida o recomendada, sus ventajas y las desventajas que se aceptan conscientemente.\n\n## Seguridad, datos y migración\nEvalúa límites de autenticación y acceso, migraciones de esquema o almacenamiento, despliegue sin interrupción, retrocompatibilidad y modos de fallo.\n\n## Reversibilidad y preguntas pendientes\nValora si la decisión es irreversible o reversible, la vía de reversión y las preguntas concretas que impiden aprobarla."
  },
  "campaign-brief-positioning": {
    "name": "Resumen y posicionamiento de campaña",
    "description": "Para preparar una campaña, posicionar un lanzamiento, planear mensajes GTM o entregables por canal.",
    "outcomeSummary": "Plan GTM con público, posicionamiento, ejes de comunicación, canales, KPI, entregables y calendario.",
    "examplePrompt": "@Resumen y posicionamiento de campaña prepara el lanzamiento de nuestra versión de seguridad empresarial del cuarto trimestre",
    "instructions": "Prepara un plan de campaña de salida al mercado (GTM) que se pueda ejecutar.\n\n## Objetivo y público\nUn objetivo comercial principal, perfil o segmento ideal (ICP) y detonante de compra o problema principal.\n\n## Posicionamiento y mensaje central\nPosicionamiento en una frase, titular atractivo y 3 argumentos basados en hechos del producto.\n\n## Canales y piezas creativas\nTabla con canal (web, correo, redes, eventos, apoyo comercial), material, llamada a la acción (CTA) y responsable.\n\n## KPI y medición del éxito\nConversión principal, señales tempranas de interacción, método de atribución, referencia y meta («Por determinar» si falta).\n\n## Calendario y lista de lanzamiento\nHitos desde el cierre del texto hasta el lanzamiento y el balance posterior. No inventes citas de clientes ni afirmaciones comparativas sin verificar."
  },
  "competitive-battlecard": {
    "name": "Ficha competitiva",
    "description": "Para crear fichas competitivas, comparativas, guiones sobre ventas ganadas o perdidas y respuestas a objeciones.",
    "outcomeSummary": "Ficha comercial con fortalezas y debilidades, guiones, preguntas reveladoras y pruebas verificadas.",
    "examplePrompt": "@Ficha competitiva crea una ficha de ventas comparando nuestra plataforma con el competidor X",
    "instructions": "Crea una ficha breve y práctica solo con hechos verificados.\n\n## Perfil y posicionamiento\nDónde destaca el competidor, su segmento, precios documentados y argumentos frente a nosotros.\n\n## Comparación directa\nMatriz breve y sincera de **nuestras ventajas**, **sus puntos fuertes** y **áreas de igualdad** para evitar sorpresas.\n\n## Guiones ante objeciones\nPara las 3–5 afirmaciones u objeciones principales, prepara respuestas según **Reconocer → Replantear → Demostrar**.\n\n## Preguntas de descubrimiento\nPropón 3–5 preguntas abiertas que revelen con naturalidad al comprador limitaciones en seguridad, TCO, dependencia o despliegue.\n\n## Pruebas y verificaciones\nUsa solo casos o comparativas comprobados. Marca afirmaciones no verificadas con «[VERIFICAR: …]» y evita rumores despectivos."
  },
  "kpi-anomaly-analysis": {
    "name": "Análisis de anomalías de KPI y métricas",
    "description": "Para diagnosticar caídas de KPI, picos, anomalías de conversión, desviaciones de ingresos o fluctuaciones del panel.",
    "outcomeSummary": "Primero calidad de datos, después segmentos, embudo, factores externos y estacionales, hipótesis priorizadas y consultas de verificación.",
    "examplePrompt": "@Análisis de anomalías de KPI y métricas averigua por qué la activación semanal cayó un 18 % el martes",
    "instructions": "Investiga la subida o bajada de forma sistemática, sin precipitar conclusiones.\n\n## 1. Definir la anomalía y comprobar primero los datos\nIndica definición exacta, referencia, cambio observado, magnitud y hora. Antes de asumir un cambio real, comprueba fallos de seguimiento, retrasos de ETL o canalización, cambios de esquema o definición, tráfico de bots y variaciones del denominador.\n\n## 2. Segmentos y embudo\nDesglosa la diferencia por los cortes más reveladores (canal de adquisición, región, plataforma o dispositivo, nivel de cliente, cohorte y etapa del embudo) para saber si es general o local.\n\n## 3. Versiones internas y factores externos o estacionales\nContrasta despliegues, cambios de precios o campañas, ciclos de facturación, festivos y efectos del día de la semana.\n\n## 4. Hipótesis priorizadas y verificación\nOrdena de 2 a 4 hipótesis por probabilidad e impacto. Especifica para cada una la consulta SQL, comprobación en el panel o búsqueda en registros que la confirme o descarte y quién actuará de inmediato. Separa hechos confirmados de hipótesis abiertas."
  }
} satisfies SkillTemplatePack;
