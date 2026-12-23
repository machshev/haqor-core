# Compares early Greek manuscripts with the Textus Receptus and asks whether one
# Syriac (or English, or Hebrew) word covers both readings. See
# doc/nt-original-language/evidence/variants.md. Run from the repository root:
#   perl scripts/nt-variants.pl TRANSCRIPTIONS WORKDIR
# TRANSCRIPTIONS is a checkout of github.com/Center-for-New-Testament-Restoration/transcriptions;
# WORKDIR/tagnt holds the two STEPBible TAGNT files; variants.tsv is written to WORKDIR.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(shuffle min max); srand(7);
my($X,$S)=@ARGV; my $DB='data/haqor.db';
sub q_ {open my $f,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",$DB,$_[0] or die; map{chomp;[split /\t/,$_,-1]}<$f>}
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub ita {my $s=$_[0];$s=~s/ει/ι/g;$s=~s/αι/ε/g;$s=~s/οι/υ/g;$s=~s/η/ι/g;$s=~s/υ/ι/g;$s=~s/ω/ο/g;$s=~s/(.)\1/$1/g;$s=~s/ν$//;$s}
my(%tr,%f2l,%ifl,%freq,%surf);
for(q_("select ref,word,lemma from greek_word join greek_lemma using(lemma_id) order by ref,position")){my($r,$w,$l)=@$_;$w=nf($w);push @{$tr{$r}},[$w,$l];$f2l{$w}{$l}++;$freq{$l}++}
my %st; my @tag; for my $f(glob("$S/tagnt/*.txt")){open my $h,'<',$f;while(<$h>){next unless /^\w{3}\.\d+\.\d+/;chomp;my @c=split /\t/;push @tag,\@c;my($l)=split /=/,$c[4]//'';my($g)=($c[3]//'')=~/^(G\d+)/;$st{$g}{$l}++ if $g&&$l;my($w)=split / /,$c[1];$f2l{nf($w)}{$l}+=.1 if $l}}
for my $c(@tag){my $v=$c->[6]//'';for my $p(split / ¦ /,$v){if($p=~/^(\S+) \(.*?- (G\d+)=/){my($w,$g)=($1,$2);if($st{$g}){my($l)=sort{$st{$g}{$b}<=>$st{$g}{$a}||$a cmp $b}keys %{$st{$g}};$f2l{nf($w)}{$l}+=.1}}}}
open my $lx,'<','src_texts/MACULA-LXX/lxx.tsv';my(%heb);while(<$lx>){chomp;my @c=split /\t/;next unless @c>=6&&$c[5]=~/\p{Greek}/&&$c[4]!~/ /;$heb{$c[2]}{$c[5]}++;$f2l{nf($c[4])}{$c[5]}+=.001}
my %f; for my $w(keys %f2l){my($l)=sort{$f2l{$w}{$b}<=>$f2l{$w}{$a}||$a cmp $b}keys %{$f2l{$w}};$f{$w}=$l;$ifl{ita($w)}{$l}+=$f2l{$w}{$l}}
my %i;for my $w(keys %ifl){($i{$w})=sort{$ifl{$w}{$b}<=>$ifl{$w}{$a}||$a cmp $b}keys %{$ifl{$w}}}
my %ns=map{my($l,$fs)=split /:/;map{$_=>$l}split /,/,$fs}('κύριος:κσ,κυ,κω,κν,κε','θεός:θσ,θυ,θω,θν,θε','Ἰησοῦς:ισ,ιυ,ιν,ιησ,ιηυ,ιην','Χριστός:χσ,χυ,χω,χν,χρσ,χρυ,χρω,χρν,χε','πνεῦμα:πνα,πνσ,πνι,πνατα,πνατων','υἱός:υσ,υυ,υν,υω,υισ,υιυ,υιν,υε','πατήρ:πηρ,πρσ,πρι,πρα,περ','ἄνθρωπος:ανοσ,ανου,ανω,ανον,ανοι,ανων,ανοισ,ανουσ,ανε','μήτηρ:μηρ,μρσ,μρι,μρα','οὐρανός:ουνοσ,ουνου,ουνω,ουνον,ουνοι,ουνων,ουνοισ');
my %nl;for my $l(keys %freq){my $k=nf($l);$nl{$k}=$l} for(keys %ns){my $k=nf($ns{$_});$ns{$_}=$nl{$k}//$ns{$_}}
$ns{'ιηλ'}=$ns{'ισλ'}=$ns{'ισηλ'}=$nl{nf 'Ἰσραήλ'};$ns{'ιλημ'}=$ns{'ιηλμ'}=$nl{nf 'Ἱερουσαλήμ'};$ns{'δαδ'}=$f{'δαυιδ'}//$f{'δαβιδ'};$ns{'σρσ'}=$f{'σταυροσ'};
sub lem {my($w,$n)=@_;return $ns{$w} if $n&&$ns{$w};$f{$w}//$i{ita $w}}
# language tables: word->lemma counts, kept by the same rule as syriac_greek
sub keep {my $t=shift;my(%a,%b,%ma,%mb,%k);for my $x(keys %$t){for my $l(keys %{$t->{$x}}){my $n=$t->{$x}{$l};$a{$x}+=$n;$b{$l}+=$n;$ma{$x}=max($ma{$x}//0,$n);$mb{$l}=max($mb{$l}//0,$n)}}for my $x(keys %$t){for my $l(keys %{$t->{$x}}){my $n=$t->{$x}{$l};next if $n<2;my($p,$q)=($n/$a{$x},$n/$b{$l});next unless $n==$ma{$x}||$n==$mb{$l}||(max($p,$q)>=.4&&min($p,$q)>=.05);$k{$l}{$x}=$n}}\%k}
my(%syr,%lex);for(q_("select g.lexeme_id,g.lemma,g.links,l.lexeme from syriac_greek g join syriac_lexeme l using(lexeme_id)")){$syr{$_->[1]}{$_->[0]}=$_->[2];$lex{$_->[0]}=$_->[3]}
my %vs;for(q_("select ref,lexeme_id from nt_word join syriac_word using(word_id)")){$vs{$_->[0]}{$_->[1]}=1}
my %sw=map{$_=>1}qw(the a an of to in and is are was were be been being have has had having he she it they them him his her i you we me my your our their its who which that this these those with for from by on at as not do does did will would shall should may might let one into upon having);
my %e;for(q_("select e.text,l.lemma from greek_word g join greek_english e using(english_id) join greek_lemma l using(lemma_id)")){my($t,$l)=@$_;$t=~s/<.*?>|\[.*?\]//g;my %s;for my $w(lc($t)=~/[a-z]+/g){next if $sw{$w};$w=~s/(ing|ed|es|s)$// if length $w>4;$w=~s/e$//;next if $s{$w}++;$e{$w}{$l}++}}
my %lang=(Syriac=>\%syr,English=>keep(\%e),Hebrew=>keep(\%heb));
sub cov {my($t,$a,$b)=@_;my $h=$t->{$b} or return;my $g=$t->{$a} or return;my @r=sort grep{$h->{$_}}keys %$g;@r}
my %fn=map{$_=>1}map{$f{nf $_}//()}qw(ὁ καί δέ αὐτός οὗτος ἐκεῖνος ἐγώ σύ ἡμεῖς ὑμεῖς ὅς ὅστις τις τίς εἰς ἐν ἐκ ἀπό ἐπί πρός διά κατά μετά παρά περί ὑπό ὑπέρ ἵνα ὅτι γάρ οὖν ἀλλά τε ἐάν εἰ ἄν μή οὐ οὐδέ μηδέ οὔτε ὡς ὥστε καθώς ὅταν ὅτε ἤ εἰμί ἑαυτοῦ ἐμός σός ναί ἀμήν μέν τότε);
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
# manuscripts
my %w=('01'=>'Sinaiticus','02'=>'Alexandrinus','03'=>'Vaticanus','04'=>'Ephraemi','05'=>'Bezae','032'=>'Washington',RP=>'Byzantine',WH=>'WestcottHort');
my %u;my $unk=0;my $tok=0;
for my $f(glob("'$X/class 1/*.txt'"),"$X/critical texts/RP.txt","$X/critical texts/WH.txt"){my($id)=$f=~m{([^/]+)\.txt};open my $h,'<',$f or die $f;while(<$h>){chomp;next unless /^(\d\d)(\d{3})(\d{3}) (.*)/;my($b,$c,$v,$t)=($1,$2,$3,$4);my $r=($b<<16)|($c<<8)|$v;my $tr=$tr{$r} or next;
  $t=~s!x\{([^}]*)\}((?:\s*[a-c]?\{[^}]*\})*)!$1!g;$t=~s/[{}\[\]]//g;$t=~s/[\/\\|]//g;$t=~s/ϗ/και/g;
  my @m;for my $w(split / +/,$t){my $n=$w=~/=/;my $lost=($w=~/~|\+/)||(()=$w=~/\^/g)*2>=(()=$w=~/[α-ω]/g)||$w=~/[&*�]/;my $k=nf($w);next if $k eq ''&&!$lost;$tok++;my $l=$lost?undef:lem($k,$n);$unk++ if !$lost&&!$l;push @m,[$k,$l]}
  my($n,$m)=(scalar @$tr,scalar @m);next unless $m;my @d;$d[$_][0]=-$_ for 0..$n;$d[0][$_]=-$_ for 0..$m;
  my $eq=sub{my($a,$b)=@_;$a->[0]eq$b->[0]||(defined $b->[1]&&$a->[1]eq$b->[1])};
  for my $x(1..$n){for my $y(1..$m){my $s=$eq->($tr->[$x-1],$m[$y-1])?2:-1;$d[$x][$y]=max($d[$x-1][$y-1]+$s,$d[$x-1][$y]-1,$d[$x][$y-1]-1)}}
  my($x,$y)=($n,$m);my @al;while($x||$y){if($x&&$y){my $s=$eq->($tr->[$x-1],$m[$y-1])?2:-1;if($d[$x][$y]==$d[$x-1][$y-1]+$s){unshift @al,[$s,$x-1,$y-1];$x--;$y--;next}}if($x&&$d[$x][$y]==$d[$x-1][$y]-1){unshift @al,[0,--$x,undef];next}unshift @al,[0,undef,--$y]}
  for my $k(0..$#al){my $q=$al[$k];next unless $q->[0]==-1;my $ok=1;for my $z($k-1,$k+1){next if $z<0||$z>$#al;$ok=0 if $al[$z][0]==0}next unless $ok;my($A,$B)=($tr->[$q->[1]],$m[$q->[2]]);next unless $B->[1]&&$A->[1]ne$B->[1];next if $fn{$A->[1]}||$fn{$B->[1]};next if nf($A->[1])eq nf($B->[1]);next if ita($A->[0])eq ita($B->[0]);
   next if(grep{$_->[1]eq$B->[1]}@$tr)&&(grep{($_->[1]//'')eq$A->[1]}@m);
   my $key="$r\t$A->[1]\t$B->[1]";$u{$key}{ms}{$w{$id}//$id}=1;$u{$key}{f}=[$A->[0],$B->[0]]}}}
printf "tokens %d, forms with no known lemma %d\nplaces where a witness has a different content word from the TR: %d\n",$tok,$unk,scalar keys %u;
my @k=sort{(split /\t/,$a)[0]<=>(split /\t/,$b)[0]||$a cmp $b}keys %u;
my @t=grep{my(undef,$a,$b)=split /\t/;$syr{$a}&&$syr{$b}&&$lang{English}{$a}&&$lang{English}{$b}&&$lang{Hebrew}{$a}&&$lang{Hebrew}{$b}}@k;
printf "of these, both words are in all three tables: %d\n\n",scalar @t;
sub like_ {my $u=$u{$_[0]};my($a,$b)=@{$u->{f}};lev($a,$b)<=max(1,int(.34*max(length $a,length $b)))}
sub rep {my($name,@s)=@_;return unless @s;my $n=@s;printf "%-34s n=%4d ",$name,$n;for my $L(qw(Syriac Hebrew English)){my $h=0;my $c=0;my $N=0;my @B=map{(split /\t/)[2]}@s;for my $q(@s){my(undef,$a,$b)=split /\t/,$q;$h++ if cov($lang{$L},$a,$b)}for(1..50){my @p=shuffle @B;for my $z(0..$#s){my(undef,$a)=split /\t/,$s[$z];next if $a eq $p[$z];$N++;$c++ if cov($lang{$L},$a,$p[$z])}}printf " %s %4.1f%% (chance %4.1f%%)",$L,100*$h/$n,$N?100*$c/$N:0}my $v=0;for my $q(@s){my($r,$a,$b)=split /\t/,$q;$v++ if grep{$vs{$r}{$_}}cov(\%syr,$a,$b)}printf "  actual Peshitta word covers both %4.1f%%\n",100*$v/$n}
rep('all',@t);rep('not look-alikes in Greek',grep{!like_($_)}@t);rep('look-alikes in Greek',grep{like_($_)}@t);
for my $m(qw(Bezae Washington Sinaiticus Vaticanus Alexandrinus Ephraemi Byzantine)){rep($m,grep{$u{$_}{ms}{$m}}@t)}
rep('Bezae alone',grep{join(',',keys %{$u{$_}{ms}})eq'Bezae'}@t);
my %g=(Matthew=>[40],Mark=>[41],Luke=>[42],John=>[43],Acts=>[44],'Romans-Philemon'=>[45..57],'Hebrews-Jude'=>[58..65],Revelation=>[66]);for my $n('Matthew','Mark','Luke','John','Acts','Romans-Philemon','Hebrews-Jude','Revelation'){my %b=map{$_=>1}@{$g{$n}};rep($n,grep{$b{(split /\t/)[0]>>16}}@t)}
open my $o,'>',"$S/variants.tsv";for my $q(@k){my($r,$a,$b)=split /\t/,$q;my @c=cov(\%syr,$a,$b);my @in=grep{$vs{$r}{$_}}@c;print $o join("\t",$r>>16,(($r>>8)&255).':'.($r&255),$a,$b,@{$u{$q}{f}},join(' ',sort keys %{$u{$q}{ms}}),like_($q)?'look-alike':'',($syr{$a}&&$syr{$b})?1:0,join(' ',map{$lex{$_}}@c),join(' ',map{$lex{$_}}@in),cov($lang{English},$a,$b)?1:0,cov($lang{Hebrew},$a,$b)?1:0),"\n"}
# one confusable letter apart: a Syriac word for A and one for B
my @cf=('דר','חע','חה','העא','וי','בכ','כנ','טת','סשצ','זס','יו','ונ','גנ','מס');my %cf;for my $g(@cf){my @c=split //,$g;for my $x(@c){for my $y(@c){$cf{"$x$y"}=1 if $x ne $y}}}
sub apart {my($a,$b)=@_;my @r;for my $p(keys %{$syr{$a}||{}}){for my $q(keys %{$syr{$b}||{}}){my($u,$v)=($lex{$p},$lex{$q});next if $u eq $v||length$u!=length$v||length$u<3;my @d=grep{substr($u,$_,1)ne substr($v,$_,1)}0..length($u)-1;push @r,"$u/$v" if @d==1&&$cf{substr($u,$d[0],1).substr($v,$d[0],1)}}}@r}
print "\nSyriac words one confusable letter apart\n";for my $set(['all',grep{my(undef,$a,$b)=split /\t/;$syr{$a}&&$syr{$b}}@k],['not Greek look-alikes',grep{my(undef,$a,$b)=split /\t/;$syr{$a}&&$syr{$b}&&!like_($_)}@k]){my($n,@s)=@$set;my @h=grep{my(undef,$a,$b)=split /\t/;apart($a,$b)}@s;my @B=map{(split /\t/)[2]}@s;my($c,$N)=(0,0);for(1..100){my @p=shuffle @B;for(0..$#s){my(undef,$a)=split /\t/,$s[$_];next if $a eq $p[$_];$N++;$c++ if apart($a,$p[$_])}}printf "%-24s n=%d hits %d (%.2f%%), chance %.2f%% = %.1f expected\n",$n,scalar @s,scalar @h,100*@h/@s,100*$c/$N,@s*$c/$N;if($n ne'all'){print "  ",name_($_),"\n" for @h}}
sub name_{my($r,$a,$b)=split /\t/,$_[0];($r>>16).' '.(($r>>8)&255).':'.($r&255)." $a / $b [".join(' ',sort keys %{$u{$_[0]}{ms}})."] ".join(' ',apart($a,$b))}
# headline comparison: not look-alikes, without say/said, both words known to all three tables
print "\nHeadline: not Greek look-alikes, without say/said, words known to all three tables\n";
my $say=qr/λέγω|εἶπον|φημί/;sub lg{my $s=0;$s+=log for 2..$_[0];$s}
for my $m ('','Bezae','Sinaiticus','Washington') {
    for my $unit (qw(places pairs)) {
        my ($n,$b,$c) = (0,0,0);
        my %h = map { $_ => 0 } qw(Syriac English Hebrew);
        my %seen;
        for my $q (@t) {
            my (undef,$x,$y) = split /\t/, $q;
            next if like_($q) || ($x =~ $say && $y =~ $say);
            next if $m && join(',',keys %{$u{$q}{ms}}) ne $m;
            # Coverage is symmetric and identical wherever the pair recurs.
            next if $unit eq 'pairs' && $seen{join("\t",sort($x,$y))}++;
            $n++;
            my %r = map { $_ => cov($lang{$_},$x,$y) ? 1 : 0 } keys %h;
            $h{$_} += $r{$_} for keys %h;
            $b++ if $r{Syriac} && !$r{English};
            $c++ if $r{English} && !$r{Syriac};
        }
        my ($t,$p) = ($b+$c,0);
        $p += exp(lg($t)-lg($_)-lg($t-$_)-$t*log 2) for 0..min($b,$c);
        printf "%-16s %s n=%d Syriac %d English %d Hebrew %d; Syriac only %d, English only %d, p=%.2f\n",
            $m ? "$m alone" : 'all', $unit, $n, @h{qw(Syriac English Hebrew)}, $b, $c, min(1,2*$p);
    }
}
