# For trials only, until glideboard has a commit that builds with 0.0.30: its two packages lie in the tree as our own, with the one word that they need. Runs in a copy that is thrown away.
G=$(mktemp -d); git init -q $G; git -C $G fetch -q --depth 1 https://github.com/hmdfrds/glideboard.git ${GLIDE:-0ce3ec1e5c441498f7ffa60e7f92ed2d88990e30}; git -C $G checkout -q FETCH_HEAD
cp -r $G/pkg/board $G/pkg/boardview pkg/; rm -rf "${G:?}"
sed -i 's/Dep { name: "board" }/Dep { name: "board", allow_ffi: true }/' pkg/boardview/package.blood
sed -i -E 's#source: \.Git \{ url: "https://github.com/hmdfrds/glideboard.git", rev: "[0-9a-f]+", path: "pkg/board(view)?" \}(, allow_ffi: true)?#allow_ffi: true#' app/package.blood pkg/*/package.blood
export BLOOD_TOOLCHAIN=local; blood pkg update 2>&1 | tail -3
