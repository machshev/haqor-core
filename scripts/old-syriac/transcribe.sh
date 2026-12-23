#!/usr/bin/env bash
# Transcribe one page: tr.sh PAGE 1, in a folder with img/p-PAGE.png (200 dpi, grey), tr/, cwd/ and transcribe-prompt.txt as tr.txt
p=$1; r=$2; o=tr/$p.$r; grep -q '^END' $o 2>/dev/null && exit 0
perl -MJSON::PP -MMIME::Base64 -e 'my($p)=@ARGV; local $/; open F,"<:raw","img/p-$p.png"; my $b=encode_base64(<F>,""); open T,"<:utf8","tr.txt"; my $t=<T>; print JSON::PP->new->utf8->encode({type=>"user",message=>{role=>"user",content=>[{type=>"image",source=>{type=>"base64",media_type=>"image/png",data=>$b}},{type=>"text",text=>$t}]}}),"\n"' $p > tr/$p.$r.in
(cd cwd && claude -p --safe-mode --tools "" --strict-mcp-config --no-session-persistence --model claude-opus-5-6 --system-prompt "You are a careful Syriac palaeographer copying a printed page." --input-format stream-json --output-format stream-json --verbose < ../tr/$p.$r.in) > tr/$p.$r.json 2> tr/$p.$r.err
perl -MJSON::PP -ne 'my $j=eval{decode_json $_} or next; binmode STDOUT,":utf8"; print "$j->{result}\n" if $j->{type} eq "result"' tr/$p.$r.json > $o; rm -f tr/$p.$r.in
