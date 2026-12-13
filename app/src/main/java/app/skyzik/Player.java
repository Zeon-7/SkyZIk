package app.skyzik;

import android.app.Activity;
import android.os.Bundle;
import android.view.*;
import android.widget.*;

public class Player extends Activity {
    VideoView video;
    int position;
    boolean playing=true;
    @Override public void onCreate(Bundle state){
        super.onCreate(state);
        if(state!=null){position=state.getInt("position");playing=state.getBoolean("playing");}
        FrameLayout frame=new FrameLayout(this);
        frame.setBackgroundColor(0xff000000);
        video=new VideoView(this);
        frame.addView(video,new FrameLayout.LayoutParams(-1,-1,Gravity.CENTER));
        setContentView(frame);
        MediaController controls=new MediaController(this);
        controls.setAnchorView(video);
        video.setMediaController(controls);
        video.setOnPreparedListener(p->{
            if(position>0)video.seekTo(position);
            if(playing)video.start();else controls.show();
        });
        video.setOnErrorListener((p,a,b)->{
            Toast.makeText(this,"Unable to play this video",Toast.LENGTH_LONG).show();
            finish();return true;
        });
        video.setOnCompletionListener(p->finish());
        video.setVideoURI(getIntent().getData());
    }
    @Override protected void onPause(){
        if(video.getDuration()>0){
            position=video.getCurrentPosition();playing=video.isPlaying();video.pause();
        }
        super.onPause();
    }
    @Override protected void onResume(){super.onResume();if(playing)video.start();}
    @Override protected void onSaveInstanceState(Bundle b){
        super.onSaveInstanceState(b);b.putInt("position",position);b.putBoolean("playing",playing);
    }
}
