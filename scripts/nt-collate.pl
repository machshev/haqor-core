# Every difference between the Textus Receptus and the transcribed Greek witnesses, by verse.
# See doc/nt-original-language/evidence/variant-review.md. Run from the repository root:
#   perl scripts/nt-collate.pl TRANSCRIPTIONS TAGNT OUTFILE BOOK...
# TAGNT is the folder of the two STEPBible TAGNT files; BOOK is 40 to 66. Books can run in parallel.
# TRANSCRIPTIONS is a checkout of github.com/Center-for-New-Testament-Restoration/transcriptions.
# Output: ref, class, TR words, witness words, first TR position, witnesses.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(max min);
my ($X,$T,$O,@bk)=@ARGV; die "usage\n" unless @bk; my %bk=map{$_=>1}@bk;
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub ita {my $s=$_[0];$s=~s/ει/ι/g;$s=~s/αι/ε/g;$s=~s/οι/υ/g;$s=~s/η/ι/g;$s=~s/υ/ι/g;$s=~s/ω/ο/g;$s=~s/νγ/γγ/g;$s=~s/νκ/γκ/g;$s=~s/νμ/μμ/g;$s=~s/νλ/λλ/g;$s=~s/(.)\1+/$1/g;$s=~s/ν$//;$s=~s/^(ουτ)οσ?$/$1/;$s}
my %ns; for ('κυριοσ:κσ,κυ,κω,κν,κε','θεοσ:θσ,θυ,θω,θν,θε','ιησουσ:ισ,ιυ,ιν,ιησ,ιηυ,ιην,ιη','χριστοσ:χσ,χυ,χω,χν,χρσ,χρυ,χρω,χρν,χε','πνευμα:πνα,πνσ,πνι,πνατα,πνατων','υιοσ:υσ,υυ,υν,υω,υισ,υιυ,υιν,υε','πατηρ:πηρ,πρσ,πρι,πρα,περ','ανθρωποσ:ανοσ,ανου,ανω,ανον,ανοι,ανων,ανοισ,ανουσ,ανε','μητηρ:μηρ,μρσ,μρι,μρα','ουρανοσ:ουνοσ,ουνου,ουνω,ουνον,ουνοι,ουνων,ουνοισ','ισραηλ:ιηλ,ισλ,ισηλ','ιερουσαλημ:ιλημ,ιηλμ','δαυιδ:δαδ','σταυροσ:στσ,στυ,στω,στν','σωτηρ:σηρ,σρσ,σρι,σρα') {my($l,$f)=split /:/;$ns{$_}=$l for split /,/,$f}
my %end=(σ=>'',υ=>'',ω=>'',ν=>'');
# a sacred name in short form equals the TR word when the stem agrees and the last letter agrees
sub same {my($a,$b,$n)=@_;return 1 if $a eq $b||ita($a) eq ita($b);if($n&&$ns{$b}){my $st=substr($ns{$b},0,$ns{$b}=~m{^(θεοσ|υιοσ)$}?2:3);return 1 if substr($a,0,length $st) eq $st&&(substr($a,-1) eq substr($b,-1)||ita($a) eq ita($ns{$b}));return 1 if $ns{$b} eq 'δαυιδ'&&$a=~/^δα[βυ]ιδ$/}0}
# parses of every form in the printed texts, to tell sound-alike words from spellings
my %ps;for my $f(glob("'$T/*.txt'")){open my $h,"<",$f or die;while(<$h>){next unless /^\w{3}\.\d/;my @c=split /\t/;my($w)=split / /,$c[1];my($g)=split / /,$c[3]//"";$ps{nf($w)}{$g}=1;while(($c[6]//"")=~/(\S+) \([^)]*\)[^¦]*?- (G\S+)/g){$ps{nf($1)}{$2}=1}}}
sub sound {my($a,$b)=@_;return 0 if $a eq $b||ita($a) ne ita($b)||!$ps{$a}||!$ps{$b};!grep{$ps{$b}{$_}}keys %{$ps{$a}}}
my(%tr,%trw);open my $q,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",'data/haqor.db','select ref,word from greek_word order by ref,position' or die;while(<$q>){chomp;my($r,$w)=split /\t/;push @{$tr{$r}},nf($w);push @{$trw{$r}},$w}
my %art=map{$_=>1}qw(ο η το του τησ τω τη τον την οι αι τα των τοισ ταισ τουσ τασ);
# accents tell the article from "or" and "who", which look alike without them
sub art_tr {my $s=$_[0];my $k=nf($s);return 0 unless $art{$k};return 1 if $k=~/^τ/;NFD($s)!~/[\x{300}\x{301}\x{342}\x{345}\x{313}]/}
my(%u,%cov);
for my $f(glob("'$X/class */*.txt'"),map{"$X/critical texts/$_.txt"}qw(RP WH)){my($c,$wn)=$f=~m{/(class \d|critical texts)/([^/]+)\.txt$};my(%v,%absent);open my $h,'<',$f or die $f;while(<$h>){chomp;next unless $bk{substr($_,0,2)}&&/^(\d\d)(\d{3})(\d{3}) (.*)/;my $r=($1<<16)|($2<<8)|$3;my $t=$4;
  if($t=~/^\s*-~?\s*$/){$absent{$r}=1 if $t!~/~/;next}
  $t=~s!x\{([^}]*)\}((?:\s*[a-c]?\{[^}]*\})*)!$1!g;$t=~s/[{}\[\]]//g;$t=~s/[\/\\|_]//g;$t=~s/ϗ/και/g;$t=~s/¯/ν/g; # a stroke over the line stands for nu
  my @m;for my $w(split / +/,$t){my $n=$w=~/=/;my $lost=$w=~/[~+&*^\$]/||0;$w=~s/\d+$//;my $k=nf($w);next if $k eq ''&&!$lost;push @m,[$k,$n,$lost]}
  # a verse the Textus Receptus does not number belongs to the one before it
  if(!$tr{$r}){$r-- while ($r&255)>1&&!$tr{$r}}next unless $tr{$r};push @{$v{$r}},@m}
 $cov{$_}++ for keys %v;my @r=sort{$a<=>$b}grep{my $r=$_;grep{!$_->[2]}@{$v{$r}}}keys %v;
 my $align=sub{my($tr,$m)=@_;my($n,$q)=(scalar @$tr,scalar @$m);my @d;$d[$_][0]=-$_ for 0..$n;$d[0][$_]=-$_ for 0..$q;
  my @e;for my $x(0..$n-1){for my $y(0..$q-1){$e[$x][$y]=$m->[$y][2]?0:same($tr->[$x],@{$m->[$y]}[0,1])?2:do{my($p,$z)=($tr->[$x],$m->[$y][0]);substr($p,0,3) eq substr($z,0,3)?0:-1.5}}}
  for my $x(1..$n){for my $y(1..$q){$d[$x][$y]=max($d[$x-1][$y-1]+$e[$x-1][$y-1],$d[$x-1][$y]-1,$d[$x][$y-1]-1)}}
  my($x,$y)=($n,$q);my @al;while($x||$y){if($x&&$y&&$d[$x][$y]==$d[$x-1][$y-1]+$e[$x-1][$y-1]){unshift @al,[$x-1,$y-1,$e[$x-1][$y-1]==2?1:0];$x--;$y--;next}if($x&&$d[$x][$y]==$d[$x-1][$y]-1){unshift @al,[--$x,undef,0];next}unshift @al,[undef,--$y,0]}\@al};
 # unmatched words at the head and the tail of a verse: TR words, witness words
 my $ends=sub{my @a=@{$_[0]};my @o;for my $w(0,1){my($p,$q)=(0,0);for($w?reverse @a:@a){last if $_->[2];$p++ if defined $_->[0];$q++ if defined $_->[1]}push @o,$p,$q}@o};
 my(%al,%e,@grp);for my $r(@r){$al{$r}=$align->($tr{$r},$v{$r});$e{$r}=[$ends->($al{$r})]}
 # neighbours that pass words over the verse break are compared as one text
 my %in=map{$_=>1}@r;my %none=map{$_=>1}grep{$tr{$_}&&!$v{$_}&&!$absent{$_}}map{$_+1}grep{$e{$_}[3]>=3}@r;my @all=sort{$a<=>$b}@r,keys %none,grep{$absent{$_}&&$tr{$_}}keys %absent;for my $r(@all){my $p=@grp?$grp[-1][-1]:undef;my $join=0;if(defined $p&&$r==$p+1){my @p=$e{$p}?@{$e{$p}}:(0,0,scalar @{$tr{$p}},0);my @q=$e{$r}?@{$e{$r}}:(scalar @{$tr{$r}},0,0,0);$join=1 if ($p[3]>=3&&$q[0]>=2)||($p[2]>=3&&$q[1]>=3)}
  if($join){push @{$grp[-1]},$r}else{push @grp,[$r]}}
 my %first=map{$_=>$v{$_}}grep{@{$v{$_}}}keys %v;my @late;
 for my $g(@grp){my(@tr,@m,@own);for my $r(@$g){push @own,[$r,$_] for 0..$#{$tr{$r}};push @tr,@{$tr{$r}};push @m,@{$v{$r}||[]}}
  if(@$g==1&&!$in{$g->[0]}){my $r=$g->[0];next if $none{$r};push @late,[$r,"@{$tr{$r}}",'',0,'whole verse',[@{$tr{$r}}]];next}
  my @al=@{@$g==1?$al{$g->[0]}:$align->(\@tr,\@m)};
  for(@al){next unless $_->[2];my($p,$z)=($tr[$_->[0]],$m[$_->[1]]);next if $z->[2]||$z->[1]||!sound($p,$z->[0]);my($r,$i)=@{$own[$_->[0]]};push @{$u{$r}{"$p\t$z->[0]\t$i"}{w}},$wn}
  my @bl;my $i=0;while($i<@al){if($al[$i][2]){$i++;next}my $j=$i;$j++ while $j<@al&&!$al[$j][2];my(@A,@B,$l);for my $k($i..$j-1){push @A,$al[$k][0] if defined $al[$k][0];if(defined $al[$k][1]){push @B,$al[$k][1];$l=1 if $m[$al[$k][1]][2]}}
   # a gap at the edge of a verse is a reading only where the text runs on, undamaged, into the next verse
   my $s=$i;$i=$j;next if $l;if(!@B&&@A>2&&$c ne 'critical texts'){next if $s&&defined $al[$s-1][1]&&$m[$al[$s-1][1]][2]&&$j==@al;next if $s==0&&!($first{$g->[0]-1}&&!$first{$g->[0]-1}[-1][2]);next if $j==@al&&!($first{$g->[-1]+1}&&!$first{$g->[-1]+1}[0][2])}
   my $at=@A?$A[0]:do{my $z=$s-1;$z-- while $z>=0&&!defined $al[$z][0];$z>=0?$al[$z][0]+.5:-.5};push @bl,{A=>[@A],B=>[@B],at=>$at}}
  my $tx=sub{join ' ',map{$tr[$_]}@{$_[0]{A}}};my $wx=sub{join ' ',map{$m[$_][0]}@{$_[0]{B}}};
  # words left out in one place and added in another are a change of order
  for my $p(@bl){next if @{$p->{B}}||$p->{o};for my $z(@bl){next if @{$z->{A}}||$z->{o}||ita($wx->($z)) ne ita($tx->($p));$p->{o}=1;$z->{o}=2;last}}
  # and where a moved phrase is also reworded, the whole stretch is one reading, not a swap of unlike words
  my $cont=sub{map{ita($_)=>1}grep{length>4&&!/^(αυτ|ειπεν|λεγει|λεγων)/}@_};
  AGAIN:{for my $p(0..$#bl){next if $bl[$p]{o};my %a=$cont->(map{$tr[$_]}@{$bl[$p]{A}});next unless %a;for my $z(0..$#bl){next if $z==$p||$bl[$z]{o};next unless grep{$a{ita($m[$_][0])}}@{$bl[$z]{B}};my($lo,$hi)=$p<$z?($p,$z):($z,$p);my @A=map{@{$_->{A}}}@bl[$lo..$hi];my @B=map{@{$_->{B}}}@bl[$lo..$hi];@A=min(map{int($_+.5)}@A,$bl[$lo]{at})..max(@A,int $bl[$hi]{at});next if !@B||@A>14;my @w=($B[0]..$B[-1]);next if @w>20||grep{$m[$_][2]}@w;splice @bl,$lo,$hi-$lo+1,{A=>[@A],B=>[@w],at=>$A[0]};redo AGAIN}}}
  for(@bl){next if ($_->{o}||0)==2;my $at=$_->{at};my($r,$i)=$at<0?@{$own[0]}:@{$own[int $at]};my $pos=$at<0?-.5:$i+$at-int $at;my($ta,$wb)=($tx->($_),$wx->($_));$wb=$ta if $_->{o};
   # a gap that covers verse after verse is told verse by verse
   if(!$_->{o}&&!@{$_->{B}}&&@{$_->{A}}&&$own[$_->{A}[0]][0]!=$own[$_->{A}[-1]][0]){my %s;push @{$s{$own[$_][0]}},$_ for @{$_->{A}};for my $q(sort{$a<=>$b}keys %s){my @w=map{$tr[$_]}@{$s{$q}};push @late,[$q,"@w",'',$own[$s{$q}[0]][1],@w==@{$tr{$q}}?'whole verse':'',[@w]]}next}
   push @late,[$r,$ta,$wb,$pos,"",[split " ",$ta]]}}
 # a passage left out here and added elsewhere in the book has been moved
 my @add=grep{$_->[1] eq ''&&$_->[2]=~/ .* .* /}@late;for my $l(@late){my($r,$a,$b,$pos,$k)=@$l;if($b eq ''&&@{$l->[5]}>3){for my $z(@add){my %s=map{ita($_)=>1}split ' ',$z->[2];my $n=grep{$s{ita($_)}}@{$l->[5]};if($n>=($k eq "whole verse"?.6:.8)*@{$l->[5]}){$b=$a;$z->[4]='moved';last}}}$l->[2]=$b}
 for(@late){push @{$u{$_->[0]}{"$_->[1]\t".($_->[4] eq 'moved'?"$_->[2]":$_->[2])."\t$_->[3]"}{w}},$wn;$u{$_->[0]}{"$_->[1]\t$_->[2]\t$_->[3]"}{k}=$_->[4] if $_->[4]}}
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
my %k;open my $o,'>',$O or die;for my $r(sort{$a<=>$b}keys %u){my %at;$at{$_}=(split /\t/,$_,-1)[2] for keys %{$u{$r}};for my $key(sort{$at{$a}<=>$at{$b}||$a cmp $b}keys %{$u{$r}}){my($p,$q,$pos)=split /\t/,$key,-1;my @a=split / /,$p;my @b=split / /,$q;my @ra=@a?map{$trw{$r}[$pos+$_]//''}0..$#a:();my @xa=map{art_tr($ra[$_])?():$a[$_]}0..$#a;my @xb=grep{!$art{$_}}@b;my $or=grep{$_ eq 'η'}@b;$or=0 if grep{art_tr($_)}@ra;my $sp=$u{$r}{$key}{k}||'';
 my $cl=$sp eq 'moved'?'order':@a==1&&@b==1&&sound($p,$q)?'sound-alike':$p eq $q?'order':$sp eq 'whole verse'?'whole verse':join('',map{ita($_)}@a) eq join('',map{ita($_)}@b)?'spelling':join(' ',sort @a) eq join(' ',sort @b)?'order':(!@xa&&!@xb&&!$or)?'article':join(' ',map{ita($_)}@xa) eq join(' ',map{ita($_)}@xb)&&!$or?'article':!@a?'added':!@b?'omitted':@a==1&&@b==1?(lev($p,$q)<=max(1,int(.34*max(length $p,length $q)))?'one word, alike':'one word, unlike'):'longer';
 $k{$cl}++;$k{"$cl, 2+ witnesses"}++ if @{$u{$r}{$key}{w}}>1;print $o join("\t",$r,$cl,$p,$q,$pos,join(' ',@{$u{$r}{$key}{w}})),"\n"}}
printf "%-36s %d\n",$_,$k{$_} for sort keys %k;printf "verses with any difference: %d of %d\n",scalar keys %u,scalar keys %cov;
