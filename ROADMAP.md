# Roadmap — ArkhMD

| Etapa | Escopo | Estado |
|---|---|---|
| 01 | Estrutura inicial, dependências, janela, interface demonstrativa, padrão de desenvolvimento | Inicialização no Arch confirmada por captura; demais verificações pendentes |
| 02 | Conversão Markdown, HTML seguro, sanitização, tabelas, listas e testes de segurança | Código entregue; homologação pendente |
| 03 | Interface de leitura, toolbar, sumário responsivo, quatro temas e ícone existente | Código entregue; homologação pendente |
| 03.1 | Correção do empacotamento da API JS e diagnóstico | Renderização do exemplo confirmada por captura |
| 03.2 | Inicialização debug com recursos incorporados | Mais de cinco ciclos debug local confirmados no Arch; release repetido e causa raiz pendentes |
| 04.1 | Arquivos: seleção explícita, Ctrl+O/Cmd+O, drag and drop HTML, validação UTF-8 e identificação | Código entregue; homologação nativa pendente |
| 04.1.1 | Corrigir Ctrl+O e arraste nativo; impedir navegação para arquivo bruto | Botão Abrir confirmado; correção entregue, validar |
| 04.1.2 | Diagnóstico do arraste pela janela nativa | Entregue; validar |
| 04.1.3 | Seletor oficial e atalho nativo da janela | Ctrl+O e arraste confirmados pelo responsável no Arch; demais verificações pendentes |
| 04.2.1 | Âncoras internas, IDs de títulos em Rust | Build e âncoras confirmados após hotfix no Arch |
| 04.2.2a | Validação de destinos externos e catálogo local copiável | Entregue; validar |
| 04.2.2b | Abertura de links no navegador padrão via Opener oficial e confirmação nativa | Funcionamento confirmado pelo responsável no Arch |
| 04.2.2c | Confirmação por ativação do link, sem barra fixa | Funcionamento confirmado pelo responsável no Arch |
| 04.2.3 | Imagens locais raster, autorização por documento, escopo de pasta | Funcionamento confirmado pelo responsável no Arch |
| 04.2.4 | Imagens remotas HTTPS raster, consentimento, DNS e limites | Funcionamento confirmado pelo responsável no Arch; auditoria de rede e SVG pendentes |
| 04.3.1 | Abertura por argumento do processo e registro opcional Linux | Funcionamento confirmado pelo responsável no Arch |
| 04.3.1a | Tema na barra inferior, modal Sobre e ícone | Layout e modal aprovados pelo responsável; ícone refinado em 04.3.1b |
| 04.3.1b | Ícone de documento verde com símbolo Markdown (M e seta) | Ícone aprovado; menu e barra de título confirmados no KDE após hotfix; demais verificações pendentes |
| 04.3.2a | Instância única Rust, encaminhamento de argumento e identificação GTK | Instância única confirmada no Arch |
| 04.3.2a.1 | Alias oculto de compatibilidade KDE/Wayland | Ícone da barra de título confirmado pelo responsável no Arch |
| 04.3.2b | Integração nativa nas demais plataformas, incluindo Finder/Launch Services | Checklist de regressão confirmado pelo responsável no Arch; homologação Windows/macOS pendente |
| 04.3.2c | Associação de arquivos nos futuros pacotes | Metadados configurados; validação de pacotes e associações reais na etapa 10 |
| 05 | Sumário, pesquisa, zoom, seleção e cópia | Planejada |
| 06 | Realce de código, alertas GitHub e compatibilidade de documentação | Planejada |
| 07 | Recentes, preferências, recarregamento automático | Planejada |
| 08 | Segurança, desempenho, documentos grandes e regressões | Planejada |
| 09 | Documentação, licenças, CI e auditoria | Planejada |
| 10 | Homologação Linux/Windows/macOS, empacotamento e primeira release | Planejada |

Pós-MVP: abas, impressão, PDF, Mermaid e matemática, somente mediante autorização. A execução do exemplo foi confirmada no Arch Linux; abertura nativa e imagens confirmadas pelo responsável no Arch; integração OS pendente de homologação. Edição fora do escopo.
