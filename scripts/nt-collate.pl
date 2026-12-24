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
sub same {my($a,$b,$n)=@_;return 1 if $a eq $b||ita($a) eq ita($b);if($n&&$ns{$b}){my $st=substr($ns{$b},0,3);return 1 if substr($a,0,3) eq $st&&(substr($a,-1) eq substr($b,-1)||ita($a) eq ita($ns{$b}));return 1 if $ns{$b} eq 'δαυιδ'&&$a=~/^δα[βυ]ιδ$/}0}
# parses of every form in the printed texts, to tell sound-alike words from spellings
my %ps;for my $f(glob("'$T/*.txt'")){open my $h,"<",$f or die;while(<$h>){next unless /^\w{3}\.\d/;my @c=split /\t/;my($w)=split / /,$c[1];my($g)=split / /,$c[3]//"";$ps{nf($w)}{$g}=1;while(($c[6]//"")=~/(\S+) \([^)]*\)[^¦]*?- (G\S+)/g){$ps{nf($1)}{$2}=1}}}
sub sound {my($a,$b)=@_;return 0 if $a eq $b||ita($a) ne ita($b)||!$ps{$a}||!$ps{$b};!grep{$ps{$b}{$_}}keys %{$ps{$a}}}
my %tr;open my $q,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",'data/haqor.db','select ref,word from greek_word order by ref,position' or die;while(<$q>){chomp;my($r,$w)=split /\t/;push @{$tr{$r}},nf($w)}
my %art=map{$_=>1}qw(ο η το του τησ τω τη τον την οι αι τα των τοισ ταισ τουσ τασ);
my(%u,%cov);
for my $f(glob("'$X/class */*.txt'"),map{"$X/critical texts/$_.txt"}qw(RP WH)){my($c,$id)=$f=~m{/(class \d|critical texts)/([^/]+)\.txt$};my $wn=$id;open my $h,'<',$f or die $f;while(<$h>){chomp;next unless $bk{substr($_,0,2)}&&/^(\d\d)(\d{3})(\d{3}) (.*)/;my($b,$ch,$v,$t)=($1,$2,$3,$4);my $r=($b<<16)|($ch<<8)|$v;my $tr=$tr{$r} or next;
 $t=~s!x\{([^}]*)\}((?:\s*[a-c]?\{[^}]*\})*)!$1!g;$t=~s/[{}\[\]]//g;$t=~s/[\/\\|_]//g;$t=~s/ϗ/και/g;next if $t=~/^\s*-\s*$/;
 my @m;for my $w(split / +/,$t){my $n=$w=~/=/;my $lost=$w=~/[~+&*^\$]/||0;$w=~s/\d+$//;my $k=nf($w);if($k eq ''&&!$lost){next}push @m,[$k,$n,$lost]}next unless grep{!$_->[2]}@m;$cov{$r}++;
 my($n,$m)=(scalar @$tr,scalar @m);my @d;$d[$_][0]=-$_ for 0..$n;$d[0][$_]=-$_ for 0..$m;
 my @e;for my $x(0..$n-1){for my $y(0..$m-1){$e[$x][$y]=$m[$y][2]?0:same($tr->[$x],@{$m[$y]}[0,1])?2:do{my($p,$z)=($tr->[$x],$m[$y][0]);substr($p,0,3) eq substr($z,0,3)?0:-1.5}}}
 for my $x(1..$n){for my $y(1..$m){$d[$x][$y]=max($d[$x-1][$y-1]+$e[$x-1][$y-1],$d[$x-1][$y]-1,$d[$x][$y-1]-1)}}
 my($x,$y)=($n,$m);my @al;while($x||$y){if($x&&$y&&$d[$x][$y]==$d[$x-1][$y-1]+$e[$x-1][$y-1]){unshift @al,[$x-1,$y-1,$e[$x-1][$y-1]==2?1:0];$x--;$y--;next}if($x&&$d[$x][$y]==$d[$x-1][$y]-1){unshift @al,[--$x,undef,0];next}unshift @al,[undef,--$y,0]}
 for(@al){next unless $_->[2];my($p,$z)=($tr->[$_->[0]],$m[$_->[1]]);next if $z->[2]||$z->[1]||!sound($p,$z->[0]);push @{$u{$r}{join("\t",$p,$z->[0])}{w}},$wn;$u{$r}{join("\t",$p,$z->[0])}{p}//=$_->[0]}
 my @bl;my $i=0;while($i<@al){if($al[$i][2]){$i++;next}my $j=$i;$j++ while $j<@al&&!$al[$j][2];my(@A,@B,$l);for my $k($i..$j-1){push @A,$al[$k][0] if defined $al[$k][0];if(defined $al[$k][1]){push @B,$m[$al[$k][1]][0]||'…';$l=1 if $m[$al[$k][1]][2]}}
  # damaged words, and gaps running to the edge of a fragment, are not readings
  my $edge=(!@B)&&($i==0||$j==@al||($i&&defined $al[$i-1][1]&&$m[$al[$i-1][1]][2]));my $s=$i;$i=$j;next if $l;next if $edge&&$c ne 'critical texts'&&@A>2;
  my $pos=@A?$A[0]:do{my $z=$s-1;$z-- while $z>=0&&!defined $al[$z][0];$z>=0?$al[$z][0]+.5:-.5};
  my @a=map{$tr->[$_]}@A;push @bl,["@a","@B",$pos]}
 # words left out in one place and added in another are a change of order
 for my $p(@bl){next if $p->[1] ne ''||$p->[3];for my $z(@bl){next if $z->[0] ne ''||$z->[3]||ita($z->[1]) ne ita($p->[0]);$_->[3]=1 for $p,$z;$p->[1]=$p->[0];last}}
 for(@bl){next if $_->[3]&&$_->[0] eq '';my $k="$_->[0]\t$_->[1]";push @{$u{$r}{$k}{w}},$wn;$u{$r}{$k}{p}//=$_->[2]}}}
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
my %k;open my $o,'>',$O or die;for my $r(sort{$a<=>$b}keys %u){for my $key(sort{$u{$r}{$a}{p}<=>$u{$r}{$b}{p}||$a cmp $b}keys %{$u{$r}}){my($a,$b)=split /\t/,$key,-1;my @a=split / /,$a;my @b=split / /,$b;
 my $cl=@a==1&&@b==1&&sound($a,$b)?'sound-alike':$a eq $b?'order':join('',map{ita($_)}@a) eq join('',map{ita($_)}@b)?'spelling':join(' ',sort @a) eq join(' ',sort @b)?'order':(!grep{!$art{$_}}@a,@b)?'article':join(' ',map{ita($_)}grep{!$art{$_}}@a) eq join(' ',map{ita($_)}grep{!$art{$_}}@b)?'article':!@a?'added':!@b?'omitted':@a==1&&@b==1?(lev($a,$b)<=max(1,int(.34*max(length $a,length $b)))?'one word, alike':'one word, unlike'):'longer';
 $k{$cl}++;$k{"$cl, 2+ witnesses"}++ if @{$u{$r}{$key}{w}}>1;print $o join("\t",$r,$cl,$a,$b,$u{$r}{$key}{p},join(' ',@{$u{$r}{$key}{w}})),"\n"}}
printf "%-36s %d\n",$_,$k{$_} for sort keys %k;printf "verses with any difference: %d of %d\n",scalar keys %u,scalar keys %cov;
