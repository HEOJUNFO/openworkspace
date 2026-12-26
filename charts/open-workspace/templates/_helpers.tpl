{{/* Expand the chart name. */}}
{{- define "open-workspace.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/* A stable fully qualified name for every object of the release. */}}
{{- define "open-workspace.fullname" -}}
{{- if .Values.fullnameOverride }}
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- $name := default .Chart.Name .Values.nameOverride }}
{{- if contains $name .Release.Name }}
{{- .Release.Name | trunc 63 | trimSuffix "-" }}
{{- else }}
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" }}
{{- end }}
{{- end }}
{{- end }}

{{/* Chart label. */}}
{{- define "open-workspace.chart" -}}
{{- printf "%s-%s" .Chart.Name .Chart.Version | replace "+" "_" | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/* Selector labels, immutable across upgrades. */}}
{{- define "open-workspace.selectorLabels" -}}
app.kubernetes.io/name: {{ include "open-workspace.name" . }}
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end }}

{{/* Common labels. */}}
{{- define "open-workspace.labels" -}}
helm.sh/chart: {{ include "open-workspace.chart" . }}
{{ include "open-workspace.selectorLabels" . }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end }}

{{/*
Selector labels for one component of the release.
{{ include "open-workspace.componentSelector" (dict "root" . "component" "media") }}
*/}}
{{- define "open-workspace.componentSelector" -}}
{{ include "open-workspace.selectorLabels" .root }}
app.kubernetes.io/component: {{ .component }}
{{- end }}

{{/* Render an image from a registry/repository/tag block. */}}
{{- define "open-workspace.image" -}}
{{- $repository := required "image.repository is required" .repository -}}
{{- $tag := required "image.tag is required" .tag | toString -}}
{{- if .registry -}}
{{- printf "%s/%s:%s" .registry $repository $tag -}}
{{- else -}}
{{- printf "%s:%s" $repository $tag -}}
{{- end -}}
{{- end }}

{{/* The Secret this chart creates for every credential and license it holds. */}}
{{- define "open-workspace.secretName" -}}
{{- if .Values.secrets.existingSecret -}}
{{- .Values.secrets.existingSecret -}}
{{- else -}}
{{- printf "%s-secrets" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end -}}
{{- end }}

{{/* Component object names. */}}
{{- define "open-workspace.postgresql.fullname" -}}
{{- printf "%s-postgresql" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "open-workspace.covers.fullname" -}}
{{- printf "%s-covers" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "open-workspace.media.fullname" -}}
{{- printf "%s-media" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "open-workspace.chat.fullname" -}}
{{- printf "%s-chat" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end }}

{{- define "open-workspace.turn.fullname" -}}
{{- printf "%s-turn" (include "open-workspace.fullname" .) | trunc 63 | trimSuffix "-" }}
{{- end }}

{{/* The address people open the workspace at. */}}
{{- define "open-workspace.url" -}}
{{- if .Values.workspace.url -}}
{{- .Values.workspace.url -}}
{{- else -}}
{{- printf "https://%s" .Values.publicHost -}}
{{- end -}}
{{- end }}

{{/*
A credential: the value given, else the one the cluster already keeps under key,
else a fresh random value. Rendered without base64 so it can feed a URL too.
{{ include "open-workspace.secretPlain" (dict "existing" $secret "key" "K" "provided" "" "fallback" (randAlphaNum 32)) }}
*/}}
{{- define "open-workspace.secretPlain" -}}
{{- if .provided -}}
{{- .provided -}}
{{- else if and .existing .existing.data (hasKey .existing.data .key) -}}
{{- index .existing.data .key | b64dec -}}
{{- else -}}
{{- .fallback -}}
{{- end -}}
{{- end }}

{{/* The STUN/TURN addresses the workspace gives devices. */}}
{{- define "open-workspace.turnUrls" -}}
{{- if .Values.turn.urls -}}
{{- .Values.turn.urls -}}
{{- else -}}
{{- $host := required "turn.host is required when turn.enabled" .Values.turn.host -}}
{{- $port := int .Values.turn.ports.listening -}}
{{- printf "stun:%s:%d,turn:%s:%d?transport=udp,turn:%s:%d?transport=tcp,turns:%s:%d?transport=tcp" $host $port $host $port $host $port $host (int .Values.turn.publicTLSPort) -}}
{{- end -}}
{{- end }}

{{/* vim: set filetype=mustache: */}}
