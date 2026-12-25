# Scores the readers of the variant review: see doc/nt-original-language/evidence/variant-review.md
#   perl scripts/nt-variant-score.pl TAGNT WORKDIR READER1 [READER2]
# READER folders hold one answer file for each block of WORKDIR/b. Writes WORKDIR/scored.tsv.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use Unicode::Normalize; use List::Util qw(max min);
my($T,$W,@R)=@ARGV; die "usage\n" unless @R;
sub nf {my $s=lc NFD($_[0]);$s=~s/\p{M}//g;$s=~s/ς/σ/g;$s=~s/[^α-ω]//g;$s}
sub lev {my($a,$b)=@_;my @p=(0..length $b);for my $x(1..length $a){my @c=($x);for my $y(1..length $b){push @c,min($p[$y]+1,$c[$y-1]+1,$p[$y-1]+(substr($a,$x-1,1)ne substr($b,$y-1,1)))}@p=@c}$p[-1]}
sub alike {my($a,$b)=@_;lev($a,$b)<=max(1,int(.34*max(length $a,length $b)))}
sub lf {my $s=0;$s+=log for 2..$_[0];$s}
sub fisher {my($a,$n,$b,$m)=@_;my $k=$a+$b;my $f=sub{exp(lf($n)+lf($m)+lf($k)+lf($n+$m-$k)-lf($n+$m)-lf($_[0])-lf($n-$_[0])-lf($k-$_[0])-lf($m-$k+$_[0]))};my $o=$f->($a);my $p=0;for(max(0,$k-$m)..min($n,$k)){my $q=$f->($_);$p+=$q if $q<=$o*1.0000001}min(1,$p)}
my %g;for my $x(glob("'$T/*.txt'")){open my $f,'<',$x or die;while(<$f>){next unless /^\w{3}\.\d/;my @c=split /\t/;my($w)=split / /,$c[1];my($k)=split / /,$c[3]//'';my($s)=split /=/,$k;$g{nf($w)}//=$s}}
my %k;open my $kf,'<',"$W/key.tsv" or die;while(<$kf>){chomp;my @c=split /\t/,$_,-1;my $d=$c[3];if($c[2] eq 'real'&&$d=~/^(one word|sound)/){my($a,$b)=@c[4,5];$d=$g{$a}&&$g{$b}?($g{$a} eq $g{$b}?'same word':alike($a,$b)?'look-alike':'other word'):'one word, form not listed'}$k{$c[0]}={n=>$c[1],k=>$c[2],c=>$d,a=>$c[4],b=>$c[5],w=>$c[6],bl=>$c[7]}}
my(@s,$bad);for my $i(0..$#R){for my $f(glob("$R[$i]/*")){next unless $f=~m{/\d+$};open my $h,'<',$f;while(<$h>){chomp;my @c=split /\t/;while(@c>4&&$c[1]=~/^[pvbn]+$/&&$c[2]=~/^[pvbn]$/){$c[1].=splice(@c,2,1)}next unless @c>=4&&$c[0]=~/^\d+$/;if($c[2]!~/^[012]$/||$c[3]!~/^[012]$/){$bad++;warn "unreadable, read again: $f: $_\n";next}$s[$i]{$c[0]}=[@c[1..$#c]]}}}
printf "answers: %s; unreadable lines %d; not answered by reader 1: %d\n",join(', ',map{scalar keys %$_}@s),$bad//0,scalar grep{!$s[0]{$_}}keys %k;
sub row {my($name,@i)=@_;@i=grep{$s[0]{$_}}@i;my $n=@i or return;my @c=(0,0,0);my @x=(0,0,0);for(@i){$c[$s[0]{$_}[1]]++;$x[$s[0]{$_}[2]]++}printf "%-44s n=%5d  A1 %5.1f%%  A2 %4d %5.1f%%  A2 with G<2 %4d   G2 %3.0f%%\n",$name,$n,100*$c[1]/$n,$c[2],100*$c[2]/$n,scalar(grep{$s[0]{$_}[1]==2&&$s[0]{$_}[2]<2}@i),100*$x[2]/$n;[$c[2],$n,scalar(grep{$s[0]{$_}[1]==2&&$s[0]{$_}[2]<2}@i)]}
my @a=sort{$a<=>$b}keys %k;my @bz=grep{$k{$_}{k} eq 'real'&&$k{$_}{w} eq '05'}@a;my %bz=map{$_=>1}@bz;
print "\n";row("real, all",grep{$k{$_}{k} eq 'real'}@a);row("  $_",do{my $c=$_;grep{$k{$_}{k} eq 'real'&&$k{$_}{c} eq $c}@a}) for('added','omitted','longer','one word, form not listed');
my %tot;for my $c('same word','look-alike','other word'){print "\n";my $r=row("real, $c",grep{$k{$_}{k} eq 'real'&&$k{$_}{c} eq $c}@a);my $nb=row("  without Bezae alone",grep{$k{$_}{k} eq 'real'&&$k{$_}{c} eq $c&&!$bz{$_}}@a);my $b=row("  Bezae alone",grep{$bz{$_}&&$k{$_}{c} eq $c}@a);my $d=row("decoy, $c",grep{$k{$_}{k} eq 'decoy'&&$k{$_}{c} eq $c}@a);my $e=row("Daniel, $c",grep{$k{$_}{k} eq 'daniel'&&$k{$_}{c} eq $c}@a);
 printf "    A2 against decoys: real p=%.3g, without Bezae p=%.3g, Bezae p=%.3g, Daniel p=%.3g\n",map{$_&&$d?fisher($_->[0],$_->[1],$d->[0],$d->[1]):1}$r,$nb,$b,$e;
 my %seen;my @p;for my $q(['real',"real pairs once"],['decoy',"decoy pairs once"]){%seen=();push @p,row("  $q->[1]",grep{$k{$_}{k} eq $q->[0]&&$k{$_}{c} eq $c&&!$seen{join ' ',sort $k{$_}{a},$k{$_}{b}}++}@a)}printf "    pairs once: p=%.3g\n",fisher(@{$p[0]}[0,1],@{$p[1]}[0,1])}
print "\nBooks (real only)\n";my %bk;push @{$bk{(split / /,$k{$_}{n})[0]}},$_ for grep{$k{$_}{k} eq 'real'}@a;my @o=sort{$bk{$a}[0]<=>$bk{$b}[0]}keys %bk;row("  $_",@{$bk{$_}}) for @o;
if(@R>1){print "\nSecond reader\n";for my $kd('real','decoy','daniel'){my @b=grep{$k{$_}{k} eq $kd&&$s[0]{$_}&&$s[1]{$_}}@a;my @t=grep{$s[0]{$_}[1]==2}@b;my @u=grep{$s[0]{$_}[1]<2}@b;printf "  %-7s first A2: %d, confirmed %d; first below 2: %d, second gave 2 to %d; both A2 and either G<2: %d\n",$kd,scalar @t,scalar(grep{$s[1]{$_}[1]==2}@t),scalar @u,scalar(grep{$s[1]{$_}[1]==2}@u),scalar(grep{$s[1]{$_}[1]==2&&min($s[0]{$_}[2],$s[1]{$_}[2])<2}@t)}}
open my $z,'>',"$W/scored.tsv" or die;for(@a){my $q=$k{$_};my $id=$_;print $z join("\t",$id,@$q{qw(n k c a b w)},map{my $r=$s[$_]{$id}||[];map{$r->[$_]//''}0..4}0..$#s),"\n"}
