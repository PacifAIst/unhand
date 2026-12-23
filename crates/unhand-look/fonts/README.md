# Fonts

| Font | Used for | Licence |
|---|---|---|
| Atkinson Hyperlegible, by the Braille Institute | English, Spanish and numbers | [OFL 1.1](atkinson-license.txt) |
| Noto Sans SC, by Adobe and Google | Chinese | [OFL 1.1](noto-sans-sc-license.txt) |

The whole Chinese font takes 16 MB, so this one only holds the characters that
Unhand says, and a few family words. A test fails if one is missing. To cut it
again, after a change to `src/words.rs`:

```sh
pip install fonttools
{ grep -oP '[^\x00-\x{2E7F}]' ../src/words.rs; echo '“”‘’…，。、：；？！（）小安妈爸女儿子'; } > han.txt
for weight in Regular Bold; do
  pyftsubset "NotoSansCJK-$weight.ttc" --font-number=2 --text-file=han.txt \
    --layout-features= --no-hinting --desubroutinize --name-IDs=0,1,2,13,14 \
    --output-file="noto-sans-sc-${weight,,}.otf"
done
```
