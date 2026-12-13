package app.skyzik;

import android.app.*;
import android.content.*;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.util.LruCache;
import android.view.*;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.*;
import org.json.*;
import java.io.*;
import java.net.*;
import java.util.*;
import java.util.concurrent.*;

public class MainActivity extends Activity {
    static final int BG=0xff01041b, CARD=0xff181f35, AQUA=0xff39eaf6, TEXT=0xfff5f6ff, DIM=0xffacb7d4;
    final ExecutorService pool=Executors.newFixedThreadPool(4);
    final LruCache<String,Bitmap> covers=new LruCache<>(32);
    SharedPreferences prefs;
    LinearLayout list;
    EditText query;
    TextView discover, library;
    ScrollView scroll;
    int generation;
    boolean saved;

    int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    GradientDrawable box(int color,int radius){
        GradientDrawable shape=new GradientDrawable();
        shape.setColor(color); shape.setCornerRadius(dp(radius)); return shape;
    }
    LinearLayout group(boolean vertical){
        LinearLayout row=new LinearLayout(this);
        row.setOrientation(vertical?LinearLayout.VERTICAL:LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL); return row;
    }
    void expand(LinearLayout row,View v){row.addView(v,new LinearLayout.LayoutParams(0,-2,1));}
    TextView label(String s,int size,int color){
        TextView v=new TextView(this); v.setText(s); v.setTextColor(color); v.setTextSize(size);
        if(size>=17)v.setTypeface(Typeface.DEFAULT_BOLD);
        v.setPadding(0,dp(4),0,dp(4)); return v;
    }
    TextView button(String s,View.OnClickListener action){
        TextView v=label(s,14,BG); v.setGravity(Gravity.CENTER); v.setTypeface(Typeface.DEFAULT_BOLD);
        v.setBackground(box(AQUA,15)); v.setPadding(dp(14),0,dp(14),0);
        v.setMinHeight(dp(48));v.setOnClickListener(action);return v;
    }
    @Override public void onCreate(Bundle state){
        super.onCreate(state);
        prefs=getSharedPreferences("library",MODE_PRIVATE);
        getWindow().setStatusBarColor(BG);getWindow().setNavigationBarColor(BG);
        LinearLayout root=group(true);root.setBackgroundColor(BG);
        root.setPadding(dp(18),dp(14),dp(18),0);
        LinearLayout header=group(false);
        ImageView mark=new ImageView(this);
        mark.setImageResource(R.drawable.logo);
        header.addView(mark,dp(40),dp(40));
        TextView brand=label("SkyZik",26,TEXT);
        brand.setPadding(dp(7),0,0,0);
        brand.setAutoSizeTextTypeUniformWithConfiguration(14,26,1,android.util.TypedValue.COMPLEX_UNIT_SP);
        brand.setSingleLine(true);
        expand(header,brand);
        header.addView(button("▶  Open video",v->pick()));
        root.addView(header);
        LinearLayout search=group(false);search.setBackground(box(CARD,16));
        query=new EditText(this);query.setHint("Search anime");query.setHintTextColor(DIM);
        query.setSingleLine();query.setTextColor(TEXT);query.setBackground(null);
        query.setPadding(dp(14),0,dp(6),0);query.setImeOptions(EditorInfo.IME_ACTION_SEARCH);
        query.setOnEditorActionListener((v,id,e)->{load(false);return true;});
        expand(search,query);search.addView(button("Search",v->load(false)));
        LinearLayout.LayoutParams sp=new LinearLayout.LayoutParams(-1,-2);
        sp.setMargins(0,dp(18),0,dp(10));root.addView(search,sp);
        LinearLayout tabs=group(false);
        discover=button("Discover",v->{query.setText("");load(false);});
        library=button("My list",v->load(true));
        expand(tabs,discover);expand(tabs,library);root.addView(tabs);
        scroll=new ScrollView(this);list=group(true);scroll.addView(list);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);
        if(state!=null){query.setText(state.getString("q"));}
        load(state!=null&&state.getBoolean("saved"));
    }
    @Override protected void onSaveInstanceState(Bundle b){
        super.onSaveInstanceState(b);
        b.putString("q",query.getText().toString());b.putBoolean("saved",saved);
    }
    HttpURLConnection connect(String url)throws IOException{
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setConnectTimeout(8000);c.setReadTimeout(10000);return c;
    }
    void load(boolean mine){
        saved=mine;int token=++generation;
        ((InputMethodManager)getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(query.getWindowToken(),0);
        query.clearFocus();
        discover.setBackground(box(mine?BG:CARD,14));library.setBackground(box(mine?CARD:BG,14));
        discover.setTextColor(mine?DIM:AQUA);library.setTextColor(mine?AQUA:DIM);
        list.removeAllViews();scroll.scrollTo(0,0);
        String q=query.getText().toString().trim();
        list.addView(label(mine?"My list":q.isEmpty()?"Popular anime":"Search results",22,TEXT));
        if(mine){
            list.addView(button("AniList  ↗  •  List and import",v->aniList()));
            for(String key:new TreeSet<>(prefs.getAll().keySet())){
                if(key.startsWith("show:"))try{card(new JSONObject(prefs.getString(key,"")));}catch(JSONException ignored){}
            }
            if(list.getChildCount()==2)list.addView(label("Your list is empty. Search for a series or add a title below.",16,DIM));
            list.addView(button("+  Add a title manually",v->manual()));return;
        }
        TextView status=label("Loading catalogue…",15,DIM);list.addView(status);
        pool.execute(()->{
            try{
                String path=q.isEmpty()?"top/anime?filter=bypopularity":"anime?q="+Uri.encode(q);
                HttpURLConnection c=connect("https://api.jikan.moe/v4/"+path+"&sfw=true&limit=18");
                StringBuilder data=new StringBuilder();
                try(BufferedReader r=new BufferedReader(new InputStreamReader(c.getInputStream(),"UTF-8"))){
                    String line;while((line=r.readLine())!=null)data.append(line);
                }finally{c.disconnect();}
                JSONArray results=new JSONObject(data.toString()).getJSONArray("data");
                if(q.isEmpty())prefs.edit().putString("popular",results.toString()).apply();
                runOnUiThread(()->{if(token==generation)render(results,status,false);});
            }catch(Exception ex){
                runOnUiThread(()->{
                    if(token!=generation)return;
                    if(q.isEmpty())try{render(new JSONArray(prefs.getString("popular","[]")),status,true);}catch(JSONException ignored){}
                    if(list.getChildCount()==2){
                        JSONArray local=starter(q);
                        render(local,status,false);
                        status.setText(local.length()>0?"Offline selection • Live catalogue unavailable":"No offline match. Retry or add manually in My list.");
                    }
                    list.addView(button("Retry",v->load(false)));
                });
            }
        });
    }
    JSONArray starter(String q){
        String[][] entries={
            {"52991","Frieren: Beyond Journey’s End","28"},
            {"20583","Haikyu!!","25"},
            {"16498","Attack on Titan","25"},
            {"50265","Spy x Family","12"},
            {"1535","Death Note","37"},
            {"5114","Fullmetal Alchemist: Brotherhood","64"},
            {"38000","Demon Slayer: Kimetsu no Yaiba","26"},
            {"20","Naruto","220"},
            {"21","One Piece","0"},
            {"1","Cowboy Bebop","26"}
        };
        JSONArray result=new JSONArray();
        for(String[] entry:entries){
            if(!entry[1].toLowerCase(Locale.ROOT).contains(q.toLowerCase(Locale.ROOT)))continue;
            try{
                result.put(new JSONObject().put("mal_id",entry[0]).put("title",entry[1])
                        .put("episodes",Integer.parseInt(entry[2])));
            }catch(JSONException ignored){}
        }
        return result;
    }
    void render(JSONArray shows,TextView status,boolean cached){
        status.setText(cached?"Last saved catalogue":shows.length()==0?"No matches. Try another title.":"Catalogue via Jikan • Tap a series for details");
        for(int i=0;i<shows.length();i++){
            JSONObject o=shows.optJSONObject(i);if(o!=null)card(o);
        }
    }
    String title(JSONObject o){return o.isNull("title_english")?o.optString("title"):o.optString("title_english");}
    String key(JSONObject o){return "show:"+o.optString("mal_id");}
    void card(JSONObject o){
        String id=key(o);
        LinearLayout row=group(false);row.setPadding(dp(10),dp(10),dp(10),dp(10));
        row.setBackground(box(CARD,17));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.bottomMargin=dp(10);
        list.addView(row,lp);
        ImageView image=new ImageView(this);image.setScaleType(ImageView.ScaleType.CENTER_CROP);
        FrameLayout poster=new FrameLayout(this);
        int[] colors={0xff493e9c,0xff176887,0xff803e77,0xff384e99,0xff25695f};
        int shade=colors[Math.floorMod(id.hashCode(),colors.length)];
        GradientDrawable sky=new GradientDrawable(GradientDrawable.Orientation.TL_BR,new int[]{shade,0xff10142e});
        sky.setCornerRadius(dp(11));
        poster.setBackground(sky);
        poster.setClipToOutline(true);
        String name=title(o).trim();
        TextView initial=label(name.isEmpty()?"✦":name.substring(0,name.offsetByCodePoints(0,1)).toUpperCase(Locale.ROOT),36,TEXT);
        initial.setGravity(Gravity.CENTER);
        poster.addView(initial,-1,-1);
        poster.addView(image,-1,-1);
        row.addView(poster,dp(78),dp(110));
        try{
            String url=o.getJSONObject("images").getJSONObject("jpg").getString("image_url");
            if(url.startsWith("https://cdn.myanimelist.net/"))cover(image,url,generation);
        }catch(JSONException ignored){}
        LinearLayout info=group(true);info.setPadding(dp(14),0,0,0);
        info.addView(label(title(o),17,TEXT));
        int total=o.optInt("episodes");
        info.addView(label((o.isNull("score")?"":"★ "+o.optString("score")+"    ")+(total>0?total+" episodes":"Episode count unknown"),13,DIM));
        int done=prefs.getInt("count:"+id,0);
        info.addView(label(prefs.contains(id)?(total>0&&done>=total?"Completed":done+" watched   •   In my list"):"+  Add to my list",14,AQUA));
        if(prefs.contains(id)&&total>0){
            ProgressBar progress=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);
            progress.setMax(total);
            progress.setProgress(done);
            progress.setProgressTintList(android.content.res.ColorStateList.valueOf(AQUA));
            info.addView(progress,-1,dp(8));
        }
        expand(row,info);row.setOnClickListener(v->details(o));
    }
    void cover(ImageView image,String url,int token){
        Bitmap cached=covers.get(url);if(cached!=null){image.setImageBitmap(cached);return;}
        pool.execute(()->{
            try{
                HttpURLConnection c=connect(url);
                try(InputStream in=c.getInputStream()){
                    Bitmap b=BitmapFactory.decodeStream(in);
                    if(b!=null){covers.put(url,b);runOnUiThread(()->{if(generation==token)image.setImageBitmap(b);});}
                }finally{c.disconnect();}
            }catch(IOException ignored){}
        });
    }
    void manual(){
        EditText input=new EditText(this);input.setHint("Series title");input.setSingleLine();
        new AlertDialog.Builder(this).setTitle("New series").setView(input).setNegativeButton("Cancel",null)
        .setPositiveButton("Save",(d,i)->{
            String name=input.getText().toString().trim();if(name.isEmpty())return;
            try{
                JSONObject o=new JSONObject().put("title",name).put("mal_id","local-"+name.toLowerCase(Locale.ROOT));
                prefs.edit().putString(key(o),o.toString()).apply();load(true);
            }catch(JSONException ignored){}
        }).show();
    }
    void editCount(int[] done, int total, Runnable update){
        EditText input = new EditText(this);
        input.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        input.setText(String.valueOf(done[0]));
        input.setSelectAllOnFocus(true);
        AlertDialog dialog = new AlertDialog.Builder(this)
            .setTitle("Episodes watched")
            .setMessage(total > 0 ? "Enter 0 to " + total : "Enter a whole number starting at 0")
            .setView(input)
            .setNegativeButton("Cancel", null)
            .setPositiveButton("Apply", null).create();
        dialog.show();
        input.requestFocus();
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v -> {
            int next;
            try {
                next = Integer.parseInt(input.getText().toString().trim());
            } catch (NumberFormatException invalid) {
                input.setError("Enter a valid whole number");
                return;
            }
            if (next < 0 || (total > 0 && next > total)) {
                input.setError(total > 0 ? "Enter 0 to " + total : "Enter 0 or more");
                return;
            }
            done[0] = next;
            update.run();
            dialog.dismiss();
        });
    }

    void details(JSONObject o){
        String id=key(o),count="count:"+id;
        int total=o.optInt("episodes");
        LinearLayout body=group(true);body.setPadding(dp(20),dp(8),dp(20),dp(12));
        if(!o.isNull("synopsis")){
            TextView summary=label(o.optString("synopsis"),15,DIM);
            ScrollView pane=new ScrollView(this);pane.addView(summary);body.addView(pane,-1,dp(135));
        }
        LinearLayout controls=group(false);
        int[] done={prefs.getInt(count,0)};
        TextView value=label("",16,TEXT);value.setGravity(Gravity.CENTER);
        Runnable update=()->value.setText(done[0]+(total>0?" / "+total:"")+" watched\nTap to edit");
        value.setOnClickListener(v -> editCount(done, total, update));
        value.setFocusable(true);
        update.run();
        controls.addView(button("−",v->{if(done[0]>0)done[0]--;update.run();}));
        expand(controls,value);
        controls.addView(button("+",v->{if(done[0]<Integer.MAX_VALUE && (total<=0||done[0]<total))done[0]++;update.run();}));
        body.addView(controls);
        body.addView(button("Find on AniList  ↗",v ->
            openAniList(Uri.parse("https://anilist.co/search/anime").buildUpon()
                .appendQueryParameter("search", title(o)).build())));
        AlertDialog.Builder b=new AlertDialog.Builder(this).setTitle(title(o)).setView(body)
        .setNegativeButton("Cancel",null).setPositiveButton(prefs.contains(id)?"Save":"Add to list",(d,i)->{
            prefs.edit().putString(id,o.toString()).putInt(count,done[0]).apply();load(true);
        });
        if(prefs.contains(id))b.setNeutralButton("Remove",(d,i)->{
            new AlertDialog.Builder(this)
                .setTitle("Remove from My list?")
                .setMessage("This will delete your saved progress for " + title(o) + ".")
                .setNegativeButton("Keep", null)
                .setPositiveButton("Remove", (confirm, which) -> {
                    prefs.edit().remove(id).remove(count).apply();
                    load(true);
                }).show();
        });
        b.show();
    }
    void openAniList(Uri link){
        try { startActivity(new Intent(Intent.ACTION_VIEW, link)); }
        catch(ActivityNotFoundException e){ message("No browser available"); }
    }

    void aniList(){
        LinearLayout panel=group(true);
        panel.setPadding(dp(20),dp(8),dp(20),dp(8));
        EditText name=new EditText(this);
        name.setHint("AniList username");
        name.setSingleLine();
        name.setText(prefs.getString("aniUser",""));
        panel.addView(name);
        panel.addView(button("Open anime list  ↗",v->{
            String user=name.getText().toString().trim();
            if(!user.matches("[A-Za-z0-9_-]{1,64}")){
                name.setError("Enter a username, not a URL");return;
            }
            prefs.edit().putString("aniUser",user).apply();
            openAniList(Uri.parse("https://anilist.co/user/").buildUpon()
                .appendPath(user).appendPath("animelist").build());
        }));
        panel.addView(label("This shortcut remembers your username on this device. Import a MediaListCollection JSON file for a one-time copy of episode counts. Changes do not sync.",14,DIM));
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("AniList")
            .setView(panel).setNegativeButton("Close",null)
            .setNeutralButton("Forget name",(d,i)->prefs.edit().remove("aniUser").apply()).create();
        panel.addView(button("Import anime JSON",v->{
            dialog.dismiss();
            try { startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"),6); }
            catch(ActivityNotFoundException e){message("No file picker available");}
        }));
        dialog.show();
    }

    void readList(Uri file){
        try(InputStream in=getContentResolver().openInputStream(file)){
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            byte[] buffer=new byte[8192];
            int n;
            while((n=in.read(buffer))!=-1){
                if(bytes.size()+n>4194304)throw new IOException();
                bytes.write(buffer,0,n);
            }
            JSONObject root=new JSONObject(bytes.toString("UTF-8"));
            if(root.has("data"))root=root.getJSONObject("data");
            if(root.has("MediaListCollection"))root=root.getJSONObject("MediaListCollection");
            JSONArray groups=root.getJSONArray("lists");
            Map<String,JSONObject> shows=new LinkedHashMap<>();
            Map<String,Integer> counts=new HashMap<>();
            for(int i=0;i<groups.length();i++){
                JSONObject group=groups.optJSONObject(i);
                JSONArray entries=group==null?null:group.optJSONArray("entries");
                if(entries==null)continue;
                for(int j=0;j<entries.length();j++){
                    JSONObject entry=entries.optJSONObject(j);
                    JSONObject media=entry==null?null:entry.optJSONObject("media");
                    if(media==null || !"ANIME".equals(media.optString("type"))
                        || media.optBoolean("isAdult"))continue;
                    int mal=media.optInt("idMal"), ani=media.optInt("id");
                    int progress=entry.optInt("progress",-1);
                    int total=Math.max(0,media.optInt("episodes"));
                    JSONObject titles=media.optJSONObject("title");
                    if(titles==null || (mal<=0 && ani<=0) || progress<0
                        || (total>0 && progress>total))continue;
                    String name=titles.isNull("english")?titles.optString("romaji",""):titles.optString("english");
                    if(name.trim().isEmpty() || name.length()>500)continue;
                    JSONObject show=new JSONObject().put("mal_id",mal>0?String.valueOf(mal):"ani:"+ani)
                        .put("title",name).put("episodes",total);
                    String id=key(show);
                    shows.put(id,show);
                    counts.put(id,Math.max(progress,counts.getOrDefault(id,0)));
                }
            }
            runOnUiThread(()->{
                if(isFinishing() || isDestroyed())return;
                if(shows.isEmpty()){message("No compatible anime entries found");return;}
                new AlertDialog.Builder(this).setTitle("Merge "+shows.size()+" anime?")
                    .setMessage("New titles will be added. For matching IDs, the higher episode count wins. Nothing is sent to AniList.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Import",(d,i)->{
                        SharedPreferences.Editor edit=prefs.edit();
                        for(String id:shows.keySet()){
                            if(!prefs.contains(id))edit.putString(id,shows.get(id).toString());
                            edit.putInt("count:"+id,Math.max(counts.get(id),prefs.getInt("count:"+id,0)));
                        }
                        edit.apply();load(true);message("Import complete");
                    }).show();
            });
        }catch(Exception | StackOverflowError e){
            runOnUiThread(()->message("Choose a MediaListCollection JSON file up to 4 MB"));
        }
    }

    void pick(){
        Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("video/*");
        try{startActivityForResult(intent,5);}catch(ActivityNotFoundException e){message("No file picker available");}
    }
    void message(String s){Toast.makeText(this,s,Toast.LENGTH_LONG).show();}
    @Override protected void onActivityResult(int code,int result,Intent data){
        super.onActivityResult(code,result,data);
        if(code==6 && result==RESULT_OK && data!=null && data.getData()!=null){
            Uri file=data.getData();
            if("content".equals(file.getScheme()))pool.execute(()->readList(file));
            return;
        }
        if(code!=5||result!=RESULT_OK||data==null||data.getData()==null)return;
        startActivity(new Intent(this,Player.class).setData(data.getData()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }
    @Override protected void onDestroy(){generation++;pool.shutdownNow();super.onDestroy();}
}
