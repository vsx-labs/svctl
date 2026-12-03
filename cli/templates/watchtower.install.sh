set -euox
{% if telegram %}
export TELEGRAM_CHAT_ID='{{ telegram_chat_id }}'
export TELEGRAM_BOT_TOKEN='{{ telegram_bot_token }}'{% endif %}
agave-watchtower \{% if monitor_active_stake %}
--monitor-active-stake \{% endif %}{% for id in validators %}
--validator-identity={{id}} \{% endfor %}
