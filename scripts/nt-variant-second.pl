# Packet for the second reader: everything the first scored A2, and as many others at random.
#   perl scripts/nt-variant-second.pl WORKDIR   (after nt-variant-score.pl has written scored.tsv)
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use List::Util 'shuffle'; srand(77);
my $W=shift or die "usage\n"; my(%t,%o); open my $s,'<',"$W/scored.tsv" or die; while(<$s>){chomp;my @c=split /\t/,$_,-1;next if $c[8] eq '';$c[8]==2?$t{$c[0]}=1:($o{$c[0]}=1)}
my @x=(shuffle sort{$a<=>$b}keys %o)[0..keys(%t)-1]; my %w=(%t,map{$_=>1}@x);
my @v; for my $f(sort{($a=~/(\d+)$/)[0]<=>($b=~/(\d+)$/)[0]}glob("$W/b/*")){open my $h,'<',$f;my($hd,@r)=('');while(<$h>){if(/^== /){push @v,[$hd,@r] if @r;$hd=$_;@r=()}elsif(/^(\d+)\. /){push @r,$_ if $w{$1}}elsif(/\S/){$hd.=$_}}push @v,[$hd,@r] if @r}
mkdir "$W/b2"; my($i,$n,$b)=(1,0,''); for(shuffle @v){$b.="\n".join('',@$_);$n+=$#$_;if($n>=30){open my $o,'>',"$W/b2/$i";print $o $b;$i++;$n=0;$b=''}} if($b){open my $o,'>',"$W/b2/$i";print $o $b}
printf "A2 %d, others %d, blocks %d\n",scalar keys %t,scalar @x,$i;
