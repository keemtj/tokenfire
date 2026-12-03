# Homebrew Formula 생성

릴리스 워크플로가 아키텍처별 bottle(`tokenfire-<버전>.<태그>.bottle.tar.gz`)을 만들어 Release에 첨부하고, `keemtj/homebrew-tap`의 `Formula/tokenfire.rb`를 생성한다. bottle이 있어야 Command Line Tools가 없는 Mac에서도 설치된다. bottle 태그는 `arm64_big_sur`(Apple Silicon)와 `big_sur`(Intel)이고, 더 새로운 macOS에서는 Homebrew가 이 bottle을 그대로 쓴다. bottle을 쓸 수 없는 환경에서는 태그 소스로 직접 빌드한다.

```sh
python3 packaging/homebrew/render.py --version 1.2.0 \
  --source-sha "$(printf '%064d' 0)" \
  --arm-sha "$(printf '%064d' 1)" --intel-sha "$(printf '%064d' 2)" \
  > tokenfire.rb
ruby -c tokenfire.rb
brew style --formula ./tokenfire.rb
```

예시는 문법 확인용 체크섬을 사용한다. 실제 배포에서 `--arm-sha`와 `--intel-sha`는 bottle 파일의 체크섬, `--source-sha`는 `archive/refs/tags/v<버전>.tar.gz`의 체크섬이다. `--repo <owner>/<repo>`로 저장소를 바꿀 수 있다.
