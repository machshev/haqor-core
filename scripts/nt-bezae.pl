# Lists the readings of Codex Bezae (gospels and Acts) that differ from the Textus
# Receptus and that no other compared witness shares. Run from the repository root:
#   perl scripts/nt-bezae.pl TRANSCRIPTIONS OUT.tsv [MANUSCRIPT, default 05 = Bezae]
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(max min);
my($X,$out,$ID)=@ARGV;$ID//="05";
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub ita {my $s=$_[0];$s=~s/ει/ι/g;$s=~s/αι/ε/g;$s=~s/οι/υ/g;$s=~s/η/ι/g;$s=~s/υ/ι/g;$s=~s/ω/ο/g;$s=~s/(.)\1/$1/g;$s=~s/(?<=[ειο])ν$//;$s=~s/^(ουκ|ουχ)$/ου/;$s}
my %ns=map{my($l,$fs)=split /:/;my @l=split /,/,$l;my @f=split /,/,$fs;map{$f[$_]=>$l[$_]}0..$#f}
 ('κυριοσ,κυριου,κυριω,κυριον,κυριε:κσ,κυ,κω,κν,κε','θεοσ,θεου,θεω,θεον:θσ,θυ,θω,θν','ιησουσ,ιησου,ιησουν,ιησουσ,ιησου,ιησουν:ισ,ιυ,ιν,ιησ,ιηυ,ιην','χριστοσ,χριστου,χριστω,χριστον,χριστοσ,χριστου,χριστω,χριστον:χσ,χυ,χω,χν,χρσ,χρυ,χρω,χρν','πνευμα,πνευματοσ,πνευματι,πνευματα:πνα,πνσ,πνι,πνατα','υιοσ,υιου,υιον:υσ,υυ,υν','πατηρ,πατροσ,πατρι,πατερα:πηρ,πρσ,πρι,πρα','ανθρωποσ,ανθρωπου,ανθρωπω,ανθρωπον,ανθρωποι,ανθρωπων,ανθρωποισ,ανθρωπουσ:ανοσ,ανου,ανω,ανον,ανοι,ανων,ανοισ,ανουσ','μητηρ,μητροσ,μητρι,μητερα:μηρ,μρσ,μρι,μρα','ουρανοσ,ουρανου,ουρανω,ουρανον,ουρανοι,ουρανων,ουρανοισ:ουνοσ,ουνου,ουνω,ουνον,ουνοι,ουνων,ουνοισ','ισραηλ,ισραηλ,ιερουσαλημ,ιερουσαλημ,δαυιδ:ιηλ,ισλ,ιλημ,ιηλμ,δαδ');
my(%T,%absent);
sub load {my($id,$f)=@_;open my $h,'<',$f or die $f;while(<$h>){chomp;next unless /^(4[0-4])(\d{3})(\d{3}) (.*)/;my($r,$t)=("$1$2$3",$4);
 $t=~s!x\{([^}]*)\}((?:\s*[a-c]?\{[^}]*\})*)!$1!g;$t=~s/[{}\[\]]//g;$t=~s/[\/\\|]//g;$t=~s/ϗ/και/g;my @w;
 for my $w(split / +/,$t){my $n=$w=~/=/;my $l=$w=~/[~+^&*�]/;my $k=nf($w);if($l&&length$k<2){push @w,'…' unless @w&&$w[-1]eq'…';next}next if $k eq'';$k=$ns{$k}//$k if $n;push @w,$k}
 $absent{$id}{$r}=1 if $t=~m{^\s*-?\s*$};$T{$id}{$r}=\@w if @w&&!(@w==1&&$w[0]eq'…')}}
load("D","$X/class 1/$ID.txt");load('TR',"$X/critical texts/KJTR.txt");load('RP',"$X/critical texts/RP.txt");load('WH',"$X/critical texts/WH.txt");
for(glob("'$X/class 1/*.txt'")){my($i)=m{([^/]+)\.txt$};next if $i eq$ID;load($i,$_)}
my @others=grep{$_ ne'D'}keys %T;
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
sub near {my($a,$b)=map{my $s=ita($_);$s=~s/ν(?=[βπμφκγχ])/μ/g;$s}@_;my $l=max(length$a,length$b);my $c=0;$c++ while $c<$l&&substr($a,$c,1)eq substr($b,$c,1);$a eq$b||($l>3&&lev($a,$b)<=1)||($c>=4&&$c>=.6*$l)}
my %small=map{$_=>1}split / /,'ο η το οι αι τα του τησ τω τη τον την των τοισ ταισ τουσ τασ και δε γαρ ουν τε μεν αν εαν';
open my $o,'>',$out;print $o "book\tverse\tTR\tBezae\tkind\tcontext in Bezae\n";my %n;
for my $r(sort keys %{$T{D}}){my $D=$T{D}{$r};my $R=$T{TR}{$r}//$T{WH}{$r}//[];my @a=map{ita $_}@$R;my @b=map{ita $_}@$D;my($n,$m)=(scalar@a,scalar@b);
 my %ot;for(@others){$ot{join " ","","^",(map{ita $_}@{$T{$_}{$r}}),"\$",""}=1 if $T{$_}{$r}}
 my @L;$L[$_][$m]=0 for 0..$n;$L[$n][$_]=0 for 0..$m;for my $i(reverse 0..$n-1){for my $j(reverse 0..$m-1){$L[$i][$j]=$a[$i]eq$b[$j]?1+$L[$i+1][$j+1]:max($L[$i+1][$j],$L[$i][$j+1])}}
 my($i,$j)=(0,0);my @seg;my $cur;my $same=0;while($i<$n||$j<$m){if($i<$n&&$j<$m&&$a[$i]eq$b[$j]){$same++;if($cur&&$same>1){push @seg,$cur;$cur=undef}elsif($cur){$cur->[4]=1}$i++;$j++;next}
  if(!$cur){$cur=[$i,$i,$j,$j]}if($i<$n&&($j>=$m||$L[$i+1][$j]>=$L[$i][$j+1])){$i++}else{$j++}$same=0;@$cur[1,3]=($i,$j)}push @seg,$cur if $cur;
 for my $s(@seg){my($i0,$i1,$j0,$j1)=@$s;$n{all}++;my $lo=max(0,$j0-1);my $hi=min($m-1,$j1);my $d=join " ",($j0?():"^"),@b[$lo..$hi],($j1<$m?():"\$");if(grep{index($_," $d ")>=0}keys %ot){$n{shared}++;next}
  my @x=@{$R}[$i0..$i1-1];my @y=@{$D}[$j0..$j1-1];if("@x@y"=~/…/){$n{damaged}++;next}
  my %p;$p{ita $_}++ for@x;$p{ita $_}-- for@y;my @df=grep{$p{$_}}keys %p;my $k;if(!@df){$k="order"}elsif(@x==@y&&!grep{!near($x[$_],$y[$_])}0..$#x){$k="spelling or ending"}elsif(!grep{!$small{$_}}grep{$p{ita $_}}(@x,@y)){$k='small words'}elsif(!@x){$k='added'}elsif(!@y){$k='omitted'}else{$k='changed'}
  $n{$k}++;$n{substr($r,0,2)}{$k}++;print $o join("\t",substr($r,0,2),(substr($r,2,3)+0).':'.(substr($r,5,3)+0),"@x","@y",$k,join ' ',@{$D}[max(0,$j0-3)..min($m-1,$j1+2)]),"\n"}}
print "$_ $n{$_}\n" for grep{!ref$n{$_}}sort keys %n;for my $b(40..44){print "$b: ",join(', ',map{"$_ $n{$b}{$_}"}sort keys %{$n{$b}}),"; verses in Bezae ",scalar(grep{/^$b/}keys %{$T{D}}),"\n"}
for my $r(sort keys %{$absent{D}}){next if grep{$absent{$_}{$r}}@others;print $o join("\t",substr($r,0,2),(substr($r,2,3)+0).':'.(substr($r,5,3)+0),join(' ',@{$T{TR}{$r}||[]}),'','whole verse absent',''),"\n"}
