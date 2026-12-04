# Homebrew Formula와 Scoop manifest 생성

릴리스 워크플로가 플랫폼별 bottle(`tokenfire-<버전>.<태그>.bottle.tar.gz`)과 Windows zip을 만들어 Release에 첨부하고, `keemtj/homebrew-tap` 저장소의 `Formula/tokenfire.rb`(Homebrew)와 `bucket/tokenfire.json`(Scoop)을 생성한다.

- bottle 태그는 `arm64_big_sur`(Apple Silicon), `big_sur`(Intel Mac), `arm64_linux`, `x86_64_linux`다. 더 새로운 macOS에서는 Homebrew가 macOS bottle을 그대로 쓴다. Linux bottle은 musl 정적 빌드라 배포판과 무관하게 실행된다.
- bottle을 쓸 수 없는 환경에서는 태그 소스로 직접 빌드한다.
- Scoop은 같은 저장소를 bucket으로 쓴다: `scoop bucket add keemtj https://github.com/keemtj/homebrew-tap`.

```sh
python3 packaging/homebrew/render.py --version 1.3.0 \
  --source-sha "$(printf '%064d' 0)" \
  --arm-sha "$(printf '%064d' 1)" --intel-sha "$(printf '%064d' 2)" \
  --linux-arm-sha "$(printf '%064d' 3)" --linux-intel-sha "$(printf '%064d' 4)" \
  > tokenfire.rb
ruby -c tokenfire.rb
brew style --formula ./tokenfire.rb

python3 packaging/scoop/render.py --version 1.3.0 --sha "$(printf '%064d' 5)" > tokenfire.json
```

예시는 문법 확인용 체크섬을 사용한다. 실제 배포에서 bottle 체크섬 인자는 각 bottle 파일의 체크섬, `--source-sha`는 `archive/refs/tags/v<버전>.tar.gz`의 체크섬, Scoop의 `--sha`는 Windows zip의 체크섬이다. `--repo <owner>/<repo>`로 저장소를 바꿀 수 있다.
