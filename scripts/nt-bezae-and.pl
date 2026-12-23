# Lists 'participle + and + main verb' in each manuscript where neither Westcott-Hort nor
# the Byzantine text has it; the clean cases were then picked by hand. Run from the root:
#   perl scripts/nt-bezae-and.pl TRANSCRIPTIONS TAGNT_DIR
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(max min); my($X,$tag)=@ARGV; my $ID="05";
my %T;
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub ita {my $s=$_[0];$s=~s/ει/ι/g;$s=~s/αι/ε/g;$s=~s/οι/υ/g;$s=~s/η/ι/g;$s=~s/υ/ι/g;$s=~s/ω/ο/g;$s=~s/(.)\1/$1/g;$s=~s/(?<=[ειο])ν$//;$s=~s/^(ουκ|ουχ)$/ου/;$s}
my %ns=map{my($l,$fs)=split /:/;my @l=split /,/,$l;my @f=split /,/,$fs;map{$f[$_]=>$l[$_]}0..$#f}
 ('κυριοσ,κυριου,κυριω,κυριον,κυριε:κσ,κυ,κω,κν,κε','θεοσ,θεου,θεω,θεον:θσ,θυ,θω,θν','ιησουσ,ιησου,ιησουν,ιησουσ,ιησου,ιησουν:ισ,ιυ,ιν,ιησ,ιηυ,ιην','χριστοσ,χριστου,χριστω,χριστον,χριστοσ,χριστου,χριστω,χριστον:χσ,χυ,χω,χν,χρσ,χρυ,χρω,χρν','πνευμα,πνευματοσ,πνευματι,πνευματα:πνα,πνσ,πνι,πνατα','υιοσ,υιου,υιον:υσ,υυ,υν','πατηρ,πατροσ,πατρι,πατερα:πηρ,πρσ,πρι,πρα','ανθρωποσ,ανθρωπου,ανθρωπω,ανθρωπον,ανθρωποι,ανθρωπων,ανθρωποισ,ανθρωπουσ:ανοσ,ανου,ανω,ανον,ανοι,ανων,ανοισ,ανουσ','μητηρ,μητροσ,μητρι,μητερα:μηρ,μρσ,μρι,μρα','ουρανοσ,ουρανου,ουρανω,ουρανον,ουρανοι,ουρανων,ουρανοισ:ουνοσ,ουνου,ουνω,ουνον,ουνοι,ουνων,ουνοισ','ισραηλ,ισραηλ,ιερουσαλημ,ιερουσαλημ,δαυιδ:ιηλ,ισλ,ιλημ,ιηλμ,δαδ');
sub load {my($id,$f)=@_;open my $h,'<',$f or die $f;while(<$h>){chomp;next unless /^(4[0-4])(\d{3})(\d{3}) (.*)/;my($r,$t)=("$1$2$3",$4);
 $t=~s!x\{([^}]*)\}((?:\s*[a-c]?\{[^}]*\})*)!$1!g;$t=~s/[{}\[\]]//g;$t=~s/[\/\\|]//g;$t=~s/ϗ/και/g;my @w;
 for my $w(split / +/,$t){my $n=$w=~/=/;my $l=$w=~/[~+^&*�]/;my $k=nf($w);if($l&&length$k<2){push @w,'…' unless @w&&$w[-1]eq'…';next}next if $k eq'';$k=$ns{$k}//$k if $n;push @w,$k}
 $T{$id}{$r}=\@w if @w&&!(@w==1&&$w[0]eq'…')}}
load("D","$X/class 1/$ID.txt");load('TR',"$X/critical texts/KJTR.txt");load('RP',"$X/critical texts/RP.txt");load('WH',"$X/critical texts/WH.txt");
for(glob("'$X/class 1/*.txt'")){my($i)=m{([^/]+)\.txt$};next if $i eq$ID;load($i,$_)}
my @others=grep{$_ ne'D'}keys %T;
my %g;for my $f(glob("$tag/*.txt")){open my $h,'<',$f;while(<$h>){next unless /^\w{3}\.\d+\.\d+/;my @c=split /\t/;my($m)=($c[3]//'')=~/=(\S+)/;next unless $m;my($w)=split / /,$c[1];$g{ita nf $w}{$m}++;while(($c[6]//'')=~/(\S+) \([^)]*\)[^¦]*?- G\w+=(\S+?)( in|$)/g){$g{ita nf $1}{$2}++}}}
my %t;for my $w(keys %g){my($b)=sort{$g{$w}{$b}<=>$g{$w}{$a}||$a cmp $b}keys %{$g{$w}};$t{$w}=$b}
my $conj=qr/^(και|δε|γαρ|ουν|αλλα|αλλ|οτι|ινα|η|τε|ουδε|μηδε|ωσ|ωστε|οσ|ησ|ου|οσ|οταν|οτε|τοτε|ει|εαν|διο|διοτι|πλην|μεν|καθωσ|οπωσ|ουτε|μητε|επει|αρα|ωσπερ|οσοι|οστισ|οιτινεσ|κακει|κακεινοσ|εωσ|οπου|αχρι|πριν)$/;
sub count {my($w)=@_;my %c;my @i=map{ita $_}@$w;my @t=map{$t{$_}//''}@i;$c{words}+=@$w;
 my($two)=join ' ',@$w[0..min(3,$#$w)];$c{'no joining word at verse start'}++ unless grep{$_=~$conj}@$w[0..min(3,$#$w)];
 for my $k(0..$#$w){my $x=$w->[$k];$c{'his/her/their after a noun'}++ if $k&&$x=~/^(αυτου|αυτησ|αυτων)$/&&$t[$k-1]=~/^N/;$c{'any my/your/his/their'}++ if $x=~/^(αυτου|αυτησ|αυτων|μου|σου|ημων|υμων)$/;
  $c{'began to'}++ if $x=~/^ηρξ(ατο|αντο)$/;$c{'pronoun repeated before its noun'}++ if $k<$#$w&&"$x $w->[$k+1]"=~/^(αυτοσ ο|αυτη η|αυτον τον|αυτην την|αυτοι οι|αυτησ τησ|αυτου του)$/&&($t[min($k+2,$#$w)]=~/^N/);
  if($t[$k]=~/^V-\w+P-N/&&(!$k||$t[$k-1]!~/^T/)){for my $j($k+1..min($#$w,$k+9)){last if $t[$j]=~/^V/;if($w->[$j]eq'και'&&$j<$#$w&&$t[$j+1]=~/^V-\w+I-/){$c{'participle, "and", main verb'}++;last}last if $w->[$j]eq'και'&&$t[min($j+1,$#$w)]=~/^V-\w+P/}}
  $c{participles}++ if $t[$k]=~/^V-\w+P-N/;$c{'"and" joined to a main verb'}++ if $x eq'και'&&$k<$#$w&&$t[$k+1]=~/^V-\w+I-/;
  if($x=~/^(οσ|ον|ην|ω|ησ|ου|οισ|ων|ουσ)$/&&$t[$k]=~/^R/){for my $j($k+2..min($#$w,$k+7)){if($w->[$j]=~/^αυτ(ου|ησ|ων|ον|ην|ουσ|ω|οισ)$/){$c{'"whom … him"'}++;last}}}}\%c}
my @f=('no joining word at verse start','participle, "and", main verb','"and" joined to a main verb','participles','his/her/their after a noun','any my/your/his/their','pronoun repeated before its noun','"whom … him"','began to');
sub hits{my($w)=@_;my @t=map{$t{ita $_}//''}@$w;my @h;for my $k(0..$#$w){if($t[$k]=~/^V-\w+P-N/&&(!$k||$t[$k-1]!~/^T/)){for my $j($k+1..min($#$w,$k+9)){last if $t[$j]=~/^V/;if($w->[$j]eq'και'&&$j<$#$w&&$t[$j+1]=~/^V-\w+I-/){push @h,[join(' ',@$w[max(0,$k-2)..min($#$w,$j+3)]),ita $w->[$k]];last}last if $w->[$j]eq'και'&&$t[min($j+1,$#$w)]=~/^V-\w+P/}}}@h}
for my $id('D','01','02','03','04','032'){my $n=0;for my $r(sort keys %{$T{$id}}){my @a=hits($T{$id}{$r})or next;my @b=(hits($T{WH}{$r}||[]),hits($T{RP}{$r}||[]));for my $h(@a){next if grep{$_->[1]eq$h->[1]}@b;$n++;printf "%s %s %d:%d %s\n",$id,substr($r,0,2),substr($r,2,3),substr($r,5,3),$h->[0]}}print "== $id: $n not in WH or Byzantine\n"}
