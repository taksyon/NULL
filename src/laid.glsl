// Floors that somebody laid: boards and slabs, every one of them a little different from its
// neighbours. The floor itself is one large face. To which piece a point belongs and how far it is
// from the next joint is worked out here. rooms/joinery.rs writes into `rim` how large the
// pieces are, because a floor has no edges of its own.
//
// Pieces of real geometry did this before. The card shades every pixel along an edge twice,
// and from afar the joints broke up into dashes.
vec4 piece=vec4(.5);                // four numbers that belong to this piece
vec2 joint_=vec2(9.),outwards=vec2(0.);   // metres to the nearest joints along x and z, and the way there
vec3 leans=vec3(0.);                // how far the surface is tilted

// `q`: place on the floor in metres. Boards run along x.
void findPiece(vec2 q,bool boards){
    vec2 size=(rim.xy-1.)*.25;
    float floor_=floor(rim.w-.5),row=floor(q.y/size.y);
    if(boards){
        // Every row has boards of its own length, so their ends never meet.
        size.x*=.62+.38*hash(vec2(row,floor_+3.));
        q.x+=size.x*9.*hash(vec2(floor_+7.,row));
    }else q.x+=size.x*fract(row*.5+floor(mod(row,4.)*.5)*.25);
    float n=floor(q.x/size.x);
    vec2 at=vec2(q.x-n*size.x,q.y-row*size.y);
    outwards=step(size*.5,at)*2.-1.;
    joint_=min(at,size-at);
    vec2 id=vec2(n,row)+floor_*vec2(13.,31.);
    piece=vec4(hash(id),hash(id+17.3),hash(id.yx+5.1),hash(id*1.7+9.2));
}
// `pixel`: how many metres of the floor one pixel covers. `bed` is what the pieces lie in.
void settle(inout vec3 base,inout float rough,vec2 pixel,vec3 bed,bool boards){
    vec2 size=(rim.xy-1.)*.25;
    float half_=(rim.z-1.)*.005;
    pixel=max(pixel,vec2(1e-4));
    // From afar one pixel holds several pieces. Then it shows what they are on average.
    vec2 many=pixel/size;
    float apart=1.-smoothstep(.3,1.,max(many.x,many.y));
    vec4 k=(piece-.5)*apart;
    // Boards from the middle of the trunk are darker, and one in nine was replaced.
    base*=boards?1.+.36*k.x+.16*apart*(step(.89,piece.y)-.11):1.+.42*k.x;
    rough*=boards?1.02+.36*k.z:1.05+.50*k.z;
    // No two of them lie quite level, so each one mirrors the room a little differently.
    leans.xz=k.yw*(boards?vec2(.008,.016):vec2(.014));
    // Feet have worn the edges round. Smaller than a pixel, that gets weaker instead of wider.
    float soft=clamp(min(size.x,size.y)*.05,.003,.009);
    vec2 wide=max(vec2(soft),pixel*1.5);
    vec2 near=(1.-smoothstep(vec2(0.),wide,joint_-half_))*soft/wide;
    leans.xz+=outwards*near*(boards?.35:.55);
    // Dirt stays where no broom gets.
    vec2 swept=smoothstep(vec2(0.),max(vec2(boards?.006:.022),pixel*1.5),joint_-half_);
    base*=1.-(boards?.16:.26)*(1.-min(swept.x,swept.y))*apart;
    // How much of the pixel is joint.
    vec2 open=clamp((min(joint_+pixel*.5,vec2(half_))-max(joint_-pixel*.5,vec2(-half_)))/pixel,0.,1.);
    open=mix(open,min(2.*half_/size,1.),smoothstep(.4,1.,many));
    float gap=open.x+open.y-open.x*open.y;
    base=mix(base,bed,gap);
    rough=mix(rough,.95,gap);
    leans*=1.-gap;
}
