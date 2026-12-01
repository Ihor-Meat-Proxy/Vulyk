
# UpdateOutboundWebhook


## Properties

Name | Type
------------ | -------------
`enabled` | boolean
`events` | Array&lt;string&gt;
`name` | string
`rotate_secret` | boolean
`url` | string

## Example

```typescript
import type { UpdateOutboundWebhook } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "enabled": null,
  "events": null,
  "name": null,
  "rotate_secret": null,
  "url": null,
} satisfies UpdateOutboundWebhook

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateOutboundWebhook
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


