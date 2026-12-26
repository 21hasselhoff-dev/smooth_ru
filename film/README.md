# Фильм

Полминуты про Smooth и короткая беззвучная петля для верха страницы. Всё, что вы видите, нарисовано кодом: программа рисует собственные виды (`smooth --render layers`), а `src/stage.py` кладёт их на стекло.

## Сборка

Нужны Git Bash, Python с `numpy scipy pillow moderngl soundfile playwright`, ffmpeg, Edge и видеокарта. Сохраните музыку как `film/audio/kv-pool.mp3`, затем:

```sh
cargo build --release
sh film/build.sh
```

Результат лежит в `film/out`, а петля заодно становится `docs/images/banner.webp`. Взглянуть на часть её можно за секунды:

```sh
python film/src/still.py a.png 960 2 1.0 b4.2 b17        # отдельные кадры; b4.2 — это такт 4.2
python film/src/proxy.py a.mp4 1280 6 b16 b28 film/audio/master.wav
```

## Где что лежит

- `src/film.py`: кадры от первого до последнего. Время — в тактах музыки, 129 в минуту.
- `src/stage.py`: камера, стекло, слова, свет и экспозиция. Движение использует пружины из `crates/motion`.
- `src/silk.glsl`: обои.
- `src/sound.py`: щелчки, хлопки и воздух, всё сделано из шума и синусов. `src/music.py` правит музыку.
- `win/w.html`: придуманные окна.

## Что поставлено

Виды — настоящие, с придуманными данными. Камера, свет, цвет, расходящийся кольцом, и то, как острова выливаются из капсулы, — от фильма. Окон, их владельцев и сообщений не существует.

## Музыка

«Pool» by KV | https://www.youtube.com/c/KVmusicprod
Royalty Free Music by https://www.free-stock-music.com/kv-pool.html
Creative Commons Attribution 4.0 International (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/

Сокращено: такты 7–15, 30–33 и с 70 до конца. Титры должны идти туда, куда идёт фильм.
