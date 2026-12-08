"""
VK extractor fix for follower-only videos.

The stock VK extractor reads vk.com/al_video.php, which answers
"Video only available to followers" for videos that play fine in a browser.
This plugin asks VK's own Video API instead: a web token made from the
session cookies for logged-in users (or a guest token for public videos),
then video.getByIds.

It replaces the built-in VK extractor, but every failure falls back to the
stock implementation, so it can only add a path, not remove one.
"""
import urllib.parse
import uuid

from yt_dlp.extractor.vk import VKIE
from yt_dlp.utils import (
    ExtractorError,
    clean_html,
    int_or_none,
    str_or_none,
    traverse_obj,
    unescapeHTML,
    url_or_none,
)


class VKApiIE(VKIE, plugin_name='vpplugin'):
    IE_NAME = 'vk'

    _APP_ID = '52461373'
    _API_VERSION = '5.282'
    _CLIENT_ID = '51552953'
    _CLIENT_SECRET = 'qgr0yWwXCrsxA1jnRtRX'
    _CLIENT_UA = 'com.vk.vkvideo.prod/1955 (iPhone, iOS 16.7.15, iPhone10,4, Scale/2.0) SAK/1.135'

    # -- auth ---------------------------------------------------------

    def _vk_cookie_header(self):
        parts = []
        for cookie in self.cookiejar:
            domain = cookie.domain or ''
            if any(d in domain for d in ('vk.com', 'vk.ru', 'vkvideo.ru')):
                parts.append(f'{cookie.name}={cookie.value}')
        return '; '.join(parts)

    def _get_web_token(self):
        cookie_header = self._vk_cookie_header()
        if not cookie_header:
            return None
        data = self._download_json(
            'https://vkvideo.ru/al_video.php', None,
            note='Fetching VK access token',
            query={'act': 'web_token'},
            data=urllib.parse.urlencode({'version': 1, 'app_id': self._APP_ID}).encode(),
            headers={
                'Content-Type': 'application/x-www-form-urlencoded',
                'Cookie': cookie_header,
                'User-Agent': self._CLIENT_UA,
            },
            fatal=False)
        entry = data[0] if isinstance(data, list) and data else data
        if not isinstance(entry, dict):
            return None
        if entry.get('error_text'):
            self.write_debug(f'VK web token refused: {entry["error_text"]}')
            return None
        return entry.get('access_token')

    def _get_guest_token(self):
        device_id = str(uuid.uuid4()).upper()
        data = self._download_json(
            'https://api.vk.ru/method/auth.getAnonymToken', None,
            note='Fetching VK guest token',
            query={
                'client_id': self._CLIENT_ID,
                'client_secret': self._CLIENT_SECRET,
                'device_id': device_id,
                'v': self._API_VERSION,
            },
            headers={'User-Agent': self._CLIENT_UA},
            fatal=False)
        token = traverse_obj(data, ('response', 'token', {str}))
        return ({'anonymous_token': token, 'device_id': device_id} if token else None)

    def _auth_params(self):
        token = self._get_web_token()
        if token:
            return {'access_token': token}
        return self._get_guest_token()

    # -- API ----------------------------------------------------------

    def _call_api(self, video_id, method, params):
        auth = self._auth_params()
        if not auth:
            return None
        payload = {**auth, **params}
        for domain in ('api.vkvideo.ru', 'api.vk.com'):
            data = self._download_json(
                f'https://{domain}/method/{method}', video_id,
                note=f'Downloading VK video info ({domain})',
                query={'v': self._API_VERSION},
                data=urllib.parse.urlencode(payload).encode(),
                headers={
                    'Content-Type': 'application/x-www-form-urlencoded',
                    'User-Agent': self._CLIENT_UA,
                },
                fatal=False)
            response = traverse_obj(data, ('response', {dict}))
            if response:
                return response
            error = traverse_obj(data, ('error', 'error_msg', {str})) or 'no response'
            self.write_debug(f'VK {method} on {domain} failed: {error}')
        return None

    # -- extraction ---------------------------------------------------

    def _extract_via_api(self, video_id):
        try:
            response = self._call_api(video_id, 'video.getByIds', {
                'videos': video_id,
                'video_fields': 'files,image,subtitles',
            })
            item = traverse_obj(response, ('items', 0, {dict}))
            if not item:
                return None

            formats, subtitles, automatic_captions = [], {}, {}
            for format_id, format_url in (item.get('files') or {}).items():
                format_url = url_or_none(format_url)
                if not format_url:
                    continue
                if format_id.startswith(('url', 'cache', 'extra_data', 'live_mp4', 'postlive_mp4', 'mp4_')):
                    height = int_or_none(self._search_regex(
                        r'^(?:url|cache|mp4_)(\d+)', format_id, 'height', default=None))
                    formats.append({
                        'format_id': format_id,
                        'url': format_url,
                        'ext': 'mp4',
                        'height': height,
                    })
                elif format_id.startswith('hls') and format_id != 'hls_live_playback':
                    fmts, subs = self._extract_m3u8_formats_and_subtitles(
                        format_url, video_id, 'mp4', 'm3u8_native',
                        m3u8_id=format_id, fatal=False)
                    formats.extend(fmts)
                    self._merge_subtitles(subs, target=subtitles)
                elif format_id.startswith('dash') and format_id not in ('dash_live_playback', 'dash_uni'):
                    fmts, subs = self._extract_mpd_formats_and_subtitles(
                        format_url, video_id, mpd_id=format_id, fatal=False)
                    formats.extend(fmts)
                    self._merge_subtitles(subs, target=subtitles)
                elif format_id == 'rtmp':
                    formats.append({'format_id': format_id, 'url': format_url, 'ext': 'flv'})
            if not formats:
                return None

            for sub in traverse_obj(item, ('subtitles', ..., {dict})):
                sub_info = {'url': url_or_none(sub.get('url')), 'ext': 'vtt'}
                if not sub_info['url']:
                    continue
                lang = sub.get('lang') or 'en'
                if sub.get('is_auto'):
                    sub_info['name'] = sub.get('title') or 'Automated captions'
                    automatic_captions.setdefault(lang, []).append(sub_info)
                else:
                    subtitles.setdefault(lang, []).append(sub_info)

            thumbnails = traverse_obj(item, ('image', ..., {
                'url': ('url', {url_or_none}),
                'width': ('width', {int}),
                'height': ('height', {int}),
            }))

            return {
                'id': video_id,
                'formats': formats,
                'subtitles': subtitles,
                'automatic_captions': automatic_captions,
                'thumbnails': thumbnails,
                'title': unescapeHTML(item.get('title') or ''),
                'description': clean_html(item.get('description')),
                'duration': int_or_none(item.get('duration')),
                'uploader_id': str_or_none(item.get('owner_id')),
                'timestamp': int_or_none(item.get('date')),
                'view_count': int_or_none(item.get('views')),
                'like_count': traverse_obj(item, ('likes', 'count'), default=int_or_none(item.get('likes'))),
                'repost_count': traverse_obj(item, ('reposts', 'count'), default=int_or_none(item.get('reposts'))),
                'comment_count': traverse_obj(item, ('comments', 'count'), default=int_or_none(item.get('comments'))),
                'is_live': item.get('live') == 2,
                '_format_sort_fields': ('res', 'source'),
            }
        except (ExtractorError, KeyError, TypeError, ValueError) as err:
            self.report_warning(f'VK API extraction failed, using the stock extractor: {err}')
            return None

    def _real_extract(self, url):
        mobj = self._match_valid_url(url)
        video_id = mobj.group('videoid')
        if video_id:
            info = self._extract_via_api(video_id)
            if info:
                return info
        return super()._real_extract(url)
