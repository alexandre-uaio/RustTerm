# Material de divulgação (Instagram e TikTok)

O resultado fica na pasta `divulgacao/`:

| Arquivo | Onde usar |
|---|---|
| `instagram-post-1.png` … `instagram-post-6.png` | Carrossel do Instagram (1080×1350), nessa ordem |
| `story-1.png`, `story-2.png` | Stories do Instagram e capa de vídeo do TikTok (1080×1920) |
| `reels-tiktok.mp4` | Reels, TikTok e Stories (vertical, 30 s) |
| `instagram-feed.mp4` | Vídeo no feed do Instagram (1080×1350, 22 s) |
| `legendas.txt` | Textos e hashtags sugeridos |

Os vídeos não têm som: escolha uma música no próprio Instagram ou TikTok ao publicar.

## Como refazer

Tudo é gerado a partir do programa de verdade, gravado pelo modo de demonstração do RustTerm.

1. Compile o programa e o codificador de vídeo:
   ```
   cargo build --release
   cargo build --release -p promo-encode
   ```
2. Grave as cenas com uma configuração de demonstração (sessões fictícias), por exemplo:
   ```
   set RUSTTERM_CONFIG=shots\demo-config.json
   target\release\rustterm.exe --size 820x1060 --side hidden --session PowerShell ^
       --record shots\promo\tall_term --seconds 30 --type-file promo\scripts\terminal_tall.txt
   target\release\rustterm.exe --size 820x1060 --side hidden --split grid --multiexec ^
       --session "Terminal 1" --session "Terminal 2" --session "Terminal 3" --session "Terminal 4" ^
       --record shots\promo\tall_multi --seconds 17 --type-file promo\scripts\multiexec.txt
   target\release\rustterm.exe --show tunnels --screenshot shots\promo\still_tunnels.png
   ```
   Outras opções: `--show about|settings|help|scanner`, `--side files|tools|macros`, `--shot-delay <s>`, `--fps <n>`.
3. Monte as imagens e os vídeos:
   ```
   python promo\make_promo.py          (tudo)
   python promo\make_promo.py images   (só as imagens)
   python promo\make_promo.py videos   (só os vídeos)
   ```
   Precisa do Python com a biblioteca Pillow.
