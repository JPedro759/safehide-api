# SafeHide API <img width="45" height="45" alt="safehide-icon" src="https://github.com/user-attachments/assets/9b2a6f28-6bef-418c-bb0b-739c24d8235d" />
 
Backend em Rust da nova versão do SafeHide!

## Como funciona a segurança
 
A criptografia acontece **no servidor** (não é zero-knowledge): o cliente envia o arquivo, e o backend o cifra antes de gravar. Caso ocorra um vazamento do banco de dados, do storage ou de backups, será encontrado apenas o conteúdo cifrado.

### Hierarquia de chaves (envelope encryption)
 
```mermaid
flowchart TD
    MK["Master key<br/>fora do banco (KMS / secret manager)"]
    UK["Chave do usuário<br/>cifrada pela master key, guardada no banco"]
    DEK["Chave do arquivo (DEK)<br/>cifrada pela chave do usuário, guardada no banco"]
    F["Arquivo cifrado<br/>no storage de objetos"]
 
    MK -->|embrulha| UK
    UK -->|embrulha| DEK
    DEK -->|cifra em chunks| F
```

- Cada arquivo tem uma **DEK (Data Encryption Key) aleatória própria**. O vazamento de uma chave afeta um arquivo só.
- A **rotação da master key** exige re-embrulhar apenas as chaves de usuário, sem tocar nos arquivos.
- Apagar uma conta pode ser feito **destruindo a chave do usuário** (crypto-shredding), o que inutiliza os arquivos dele, backups incluídos.

### Criptografia de arquivos
 
- Algoritmo: `XChaCha20-Poly1305`.
- **Em chunks** (construção STREAM), para processar vídeos grandes sem carregá-los na memória e permitir *Range requests* (seek no player).
- O nome original do arquivo também é cifrado.
- Miniaturas (fotos e vídeos) são cifradas da mesma forma.

## Arquitetura - Onion Architecture

| Camada | Responsabilidade |
|---|---|
| `domain` | Entidades, value objects e regras de negócio. Define as **traits** dos repositórios. Não depende de nenhuma outra camada. |
| `application` | Casos de uso e as portas para serviços externos (hash de senha, cifra, storage, tokens). |
| `infrastructure` | Implementações concretas das portas: repositórios com PostgreSQL, criptografia, storage de objetos. |
| `presentation` | API HTTP: rotas, DTOs, autenticação e conversão de erros em respostas. |
