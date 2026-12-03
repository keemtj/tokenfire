# Homebrew Formula 생성

릴리스 워크플로가 각 아키텍처의 `.tar.gz.sha256` 파일에서 체크섬을 읽고 `keemtj/homebrew-tap`의 `Formula/tokenfire.rb`를 생성한다. 버전은 `v` 없이 입력한다.

```sh
python3 packaging/homebrew/render.py --version 1.2.0 \
  --arm-sha "$(printf '%064d' 0)" --intel-sha "$(printf '%064d' 1)" \
  > tokenfire.rb
ruby -c tokenfire.rb
brew style --formula ./tokenfire.rb
```

예시는 문법 확인용 체크섬을 사용한다. 실제 배포에는 첨부 압축 파일의 체크섬을 넣는다. `--repo <owner>/<repo>`로 릴리스 자산을 받을 저장소를 바꿀 수 있다.
