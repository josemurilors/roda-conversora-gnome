# Roda conversora para GNOME

Arraste arquivos no Arquivos, segure **Shift** e solte num formato. A cópia convertida
fica ao lado do original e uma notificação avisa o resultado.

![Roda com os formatos de imagem durante um arrasto](screenshot.png)

Três peças: extensão do GNOME (`extension/`), roda em Rust + GTK4 (`wheel/`) e
`convert.py`, que usa o conversor do [Open-Tangerine](https://github.com/sintaxerrorpvtltd/Open-Tangerine).

Projeto independente, sem vínculo com Tangerine for Mac nem com a Sintax Error.
Licença GPL-3.0-only, como o Open-Tangerine.

## Formatos

| Arquivo | Opções |
|---|---|
| Imagem (PNG, JPEG, WebP, TIFF, BMP, AVIF) | PNG, JPEG, WEBP, TIFF, BMP, PDF |
| PDF | texto, dividir, juntar (2 ou mais) |
| Word (`.docx`) | texto, PDF só com texto |
| Legenda | SRT ↔ VTT |
| Áudio e vídeo (precisa de `ffmpeg`) | MP4, WEBM, MP3, WAV, FLAC, OGG |

## Instalar

Testado só no Ubuntu 26.04 (GNOME 50, Wayland). Precisa também do Rust (`cargo`).

```bash
sudo apt install libgtk-4-dev python3-venv libnotify-bin
```

```bash
./install.sh
```

Saia e entre na sessão e ative:

```bash
gnome-extensions enable roda-conversora@local
```

## Quadrado escuro em volta da roda

A extensão *Rounded Window Corners* desenha uma sombra mesmo em janela transparente.
Inclua `local.rodaconversora.wheel` na lista de exceções (*blacklist*) dela.

## Remover

```bash
gnome-extensions uninstall roda-conversora@local
```

## Limites

- Só o Arquivos (Nautilus); só a roda de conversão.
- Sem barra de progresso nem cancelar; cada arquivo tem limite de 3 minutos.
- Soltar **fora** da roda com Shift segurado é o gesto normal do GNOME para **mover**.
- Não mova esta pasta sem rodar `install.sh` de novo.
