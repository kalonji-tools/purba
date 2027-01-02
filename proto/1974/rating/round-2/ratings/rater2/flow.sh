# $1 test file; parallel run, put the files back, run the printed rerun command as it is
here=$PWD; cp -r "$here" "$here.bak"
purba "$1" --cases-at-once 4 > "$here.out"
cmd=$(grep '^rerun' "$here.out" | sed 's/.*: purba/purba/')
cp .purba/failed.q "$here.q"
echo "printed: $cmd"; echo "failed.q: $(cat "$here.q")"
[ "$2" = keep ] || { rm -rf ./*; cp -r "$here.bak"/* .; }
$cmd | grep -v passed$
